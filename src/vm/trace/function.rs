//! Specialize side-effect-free straight-line functions for homogeneous arguments.
//! Each result owns a slot so every float intermediate can be checked before commit.
use super::{native::Kernel, Engine, Math, Operand, Relaxed, Step, Value, I, SLOTS};
use std::sync::{Arc, OnceLock};

#[derive(Default)]
pub(in crate::vm) struct Specializations {
    ints: OnceLock<Option<Function>>,
    floats: OnceLock<Option<Function>>,
}
struct Function {
    kernel: Arc<Kernel>,
    constants: Vec<(usize, i64)>,
    result: usize,
    used: usize,
}
impl Specializations {
    pub(in crate::vm) fn call(
        &self,
        engine: &Engine,
        code: &[I],
        args: &[Value],
        functions: &crate::vm::Functions,
    ) -> Option<Value> {
        if args.len() >= SLOTS {
            return None;
        }
        let fp = match args.first() {
            Some(Value::Float(_)) => true,
            Some(Value::Int(_)) => false,
            _ => return None,
        };
        let mut frame = [0i64; SLOTS];
        for (n, v) in args.iter().enumerate() {
            frame[n] = match (fp, v) {
                (true, Value::Float(x)) if x.is_finite() => x.to_bits() as i64,
                (false, Value::Int(x)) => *x,
                _ => return None,
            };
        }
        let slot = if fp { &self.floats } else { &self.ints };
        let f = slot
            .get_or_init(|| Function::lower(engine, code, args.len(), fp, functions))
            .as_ref()?;
        for &(pos, value) in &f.constants {
            frame[pos] = value;
        }
        if !f.kernel.execute(&mut frame)
            || fp
                && frame[..f.used]
                    .iter()
                    .any(|n| !f64::from_bits(*n as u64).is_finite())
        {
            engine.bailouts.fetch_add(1, Relaxed);
            return None;
        }
        engine.functions.fetch_add(1, Relaxed);
        engine.completed.fetch_add(1, Relaxed);
        if fp {
            engine.floats.fetch_add(1, Relaxed);
            Some(Value::Float(f64::from_bits(frame[f.result] as u64)))
        } else {
            Some(Value::Int(frame[f.result]))
        }
    }
}
struct Plan {
    steps: Vec<Step>,
    constants: Vec<(usize, i64)>,
    result: usize,
    used: usize,
}
impl Function {
    fn lower(
        engine: &Engine,
        code: &[I],
        arity: usize,
        fp: bool,
        functions: &crate::vm::Functions,
    ) -> Option<Self> {
        let plan = Plan::lower(engine.simd, code, arity, fp, functions)?;
        Some(Self {
            kernel: engine.kernel(&plan.steps)?,
            constants: plan.constants,
            result: plan.result,
            used: plan.used,
        })
    }
}
impl Plan {
    fn lower(
        simd: bool,
        code: &[I],
        arity: usize,
        fp: bool,
        functions: &crate::vm::Functions,
    ) -> Option<Self> {
        const VIRTUAL: usize = 256;
        let limit = if fp { SLOTS } else { VIRTUAL };
        let mut bindings = [None; VIRTUAL];
        for (i, binding) in bindings.iter_mut().enumerate().take(arity) {
            *binding = Some(i);
        }
        let mut typed = [fp; VIRTUAL];
        let mut next = arity;
        let mut constants = Vec::new();
        let mut stack = Vec::new();
        let mut steps = Vec::new();
        let expanded = inline(code, arity, functions)?;
        let mut checked_vars = std::collections::HashMap::new();
        for op in &expanded {
            match *op {
                I::Offset(_) => continue,
                I::Check {
                    ref expected,
                    parameter,
                    ..
                } => {
                    // The caller already verified that every argument has this
                    // specialization's numeric type. Constants may still be ints.
                    use crate::compiler::Type;
                    let slot = match parameter {
                        Some(i) if i < arity => i,
                        Some(_) => return None,
                        None => *stack.last()?,
                    };
                    let actual = if typed[slot] { Type::Float } else { Type::Int };
                    if let Type::Var(i) | Type::Numeric(i) | Type::Scalar(i) = expected {
                        if parameter.is_some() {
                            checked_vars.insert(*i, actual.clone());
                        }
                        if checked_vars.get(i) != Some(&actual) {
                            return None;
                        }
                    } else if *expected != actual {
                        return None;
                    }
                }
                I::Load(s) => stack.push((*bindings.get(s)?)?),
                I::Store(s) => *bindings.get_mut(s)? = Some(stack.pop()?),
                I::Const(n) if next < limit => {
                    if fp && n.unsigned_abs() > 1 << 53 {
                        return None;
                    }
                    typed[next] = false;
                    constants.push((next, if fp { (n as f64).to_bits() as i64 } else { n }));
                    stack.push(next);
                    next += 1;
                }
                I::Float(x) if fp && next < limit && x.is_finite() => {
                    constants.push((next, x.to_bits() as i64));
                    stack.push(next);
                    next += 1;
                }
                I::Neg if next + 1 < limit => {
                    // VM semantics are 0 - x, including signed zero and checked i64::MIN.
                    let x = stack.pop()?;
                    if fp && !typed[x] {
                        return None;
                    }
                    let zero = next;
                    constants.push((zero, 0));
                    next += 1;
                    steps.push(if fp {
                        Step::Float(next, zero, x, Math::Sub)
                    } else {
                        Step::Sub(next, zero, Operand::Local(x))
                    });
                    stack.push(next);
                    next += 1;
                }
                I::Add | I::Sub | I::Mul | I::Div if next < limit => {
                    let b = stack.pop()?;
                    let a = stack.pop()?;
                    let step = if fp {
                        if !typed[a] && !typed[b] {
                            return None;
                        }
                        let op = match op {
                            I::Add => Math::Add,
                            I::Sub => Math::Sub,
                            I::Mul => Math::Mul,
                            _ => Math::Div,
                        };
                        Step::Float(next, a, b, op)
                    } else {
                        let rhs = Operand::Local(b);
                        match op {
                            I::Add => Step::Add(next, a, rhs),
                            I::Sub => Step::Sub(next, a, rhs),
                            I::Mul => Step::Mul(next, a, rhs),
                            _ => return None,
                        }
                    };
                    steps.push(step);
                    stack.push(next);
                    next += 1;
                }
                I::Return if !steps.is_empty() && stack.len() == 1 => {
                    let mut result = stack[0];
                    if !fp {
                        allocate(&mut steps, &mut result, arity, &mut constants, next)?;
                        constants.sort_unstable_by_key(|entry| entry.0);
                        constants.dedup_by_key(|entry| entry.0);
                    }
                    if fp && !typed[result] {
                        return None;
                    }
                    if fp && simd {
                        vectorize(&mut steps);
                    }
                    steps.push(Step::Jump(steps.len() + 1));
                    return Some(Self {
                        steps,
                        constants,
                        result,
                        used: next,
                    });
                }
                _ => return None,
            }
        }
        None
    }
}

// This pass runs before insertion of any jumps, on a straight-line SSA sequence.
// Both source pairs must precede the first destination, ruling out dependencies.
fn vectorize(steps: &mut Vec<Step>) {
    #[cfg(target_arch = "aarch64")]
    if !std::arch::is_aarch64_feature_detected!("neon") {
        return;
    }
    let mut i = 0;
    let mut out = 0;
    while i < steps.len() {
        let mut step = steps[i];
        if let (Step::Float(d, a, b, op), Some(&Step::Float(e, c, f, next))) =
            (step, steps.get(i + 1))
        {
            if next == op && e == d + 1 && c == a + 1 && f == b + 1 && c < d && f < d {
                step = Step::Pair(d, a, b, op);
                i += 1;
            }
        }
        steps[out] = step;
        out += 1;
        i += 1;
    }
    steps.truncate(out);
}

// Expand arithmetic calls in private local ranges. Nested argument stores
// consume the stack in reverse order. Keep original bytecode for deoptimization.
fn inline(code: &[I], arity: usize, functions: &crate::vm::Functions) -> Option<Vec<I>> {
    fn expand(
        code: &[I],
        base: usize,
        arity: usize,
        depth: usize,
        functions: &crate::vm::Functions,
        out: &mut Vec<I>,
    ) -> Option<()> {
        if depth > 4 || code.len() > 256 {
            return None;
        }
        let mut end = base.checked_add(arity)?;
        for op in code {
            if let I::Load(s) | I::Store(s) = op {
                end = end.max(base.checked_add(*s)?.checked_add(1)?);
            }
        }
        if end > 256 {
            return None;
        }
        for op in code {
            if out.len() >= 256 {
                return None;
            }
            match op {
                I::Return => {
                    if depth == 0 {
                        out.push(I::Return);
                    }
                    return Some(());
                }
                I::Call(name, n) => {
                    let f = functions.entries.get(name)?;
                    if f.arity != *n || *n > SLOTS || f.code.len() > 64 {
                        return None;
                    }
                    for i in (0..*n).rev() {
                        out.push(I::Store(end + i));
                    }
                    expand(&f.code, end, *n, depth + 1, functions, out)?;
                }
                I::Load(i) => out.push(I::Load(base + i)),
                I::Store(i) => out.push(I::Store(base + i)),
                I::Check { .. } if depth == 0 => out.push(op.clone()),
                I::Offset(_)
                | I::Const(_)
                | I::Float(_)
                | I::Neg
                | I::Add
                | I::Sub
                | I::Mul
                | I::Div => out.push(op.clone()),
                _ => return None,
            }
        }
        None
    }
    let mut out = Vec::new();
    expand(code, 0, arity, 0, functions, &mut out)?;
    Some(out)
}

// Linear scan over virtual integer values. Inputs and constants are live at
// entry. Recycle any expired slot, including unused intermediate results.
fn allocate(
    steps: &mut [Step],
    result: &mut usize,
    arity: usize,
    constants: &mut [(usize, i64)],
    count: usize,
) -> Option<()> {
    let mut last = vec![0; count];
    last[*result] = steps.len() + 1;
    for (i, step) in steps.iter().enumerate() {
        let (Step::Add(_, a, Operand::Local(b))
        | Step::Sub(_, a, Operand::Local(b))
        | Step::Mul(_, a, Operand::Local(b))) = step
        else {
            return None;
        };
        for &v in [a, b] {
            last[v] = last[v].max(i + 1);
        }
    }
    let mut slots: Vec<_> = (0..count).collect();
    let mut until = [0; SLOTS];
    until[..arity].copy_from_slice(&last[..arity]);
    // Equal literals share one entry slot for their combined lifetime.
    let mut positions = std::collections::HashMap::new();
    for (v, value) in constants.iter_mut() {
        let next = arity + positions.len();
        let pos = *positions.entry(*value).or_insert(next);
        if pos >= SLOTS {
            return None;
        }
        until[pos] = until[pos].max(last[*v]);
        slots[*v] = pos;
        *v = pos;
    }
    for (i, step) in steps.iter_mut().enumerate() {
        let (Step::Add(d, a, Operand::Local(b))
        | Step::Sub(d, a, Operand::Local(b))
        | Step::Mul(d, a, Operand::Local(b))) = step
        else {
            return None;
        };
        *a = slots[*a];
        *b = slots[*b];
        let pos = until.iter().position(|&end| end <= i + 1)?;
        until[pos] = last[*d];
        slots[*d] = pos;
        *d = pos;
    }
    *result = slots[*result];
    Some(())
}

#[cfg(target_arch = "x86_64")]
pub(crate) fn object_image(code: &[I]) -> Option<Vec<u8>> {
    let mut functions = crate::vm::Functions {
        entries: Default::default(),
        input: None,
        on_break: None,
        jit: None,
    };
    for instr in code {
        if let I::DefineFunction(name, args, body) = instr {
            std::sync::Arc::get_mut(&mut functions.entries)?.insert(
                name.clone(),
                crate::vm::Function::new(args.len(), body.clone()),
            );
        }
    }
    let kernel = functions.entries.get("kernel")?;
    if kernel.arity >= SLOTS {
        return None;
    }
    let p = Plan::lower(false, &kernel.code, kernel.arity, false, &functions)?;
    super::native::object_image(&p.steps, &p.constants, p.result)
}
