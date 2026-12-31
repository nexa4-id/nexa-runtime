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
impl Function {
    fn lower(
        engine: &Engine,
        code: &[I],
        arity: usize,
        fp: bool,
        functions: &crate::vm::Functions,
    ) -> Option<Self> {
        let mut bindings = [None; SLOTS];
        for (i, binding) in bindings.iter_mut().enumerate().take(arity) {
            *binding = Some(i);
        }
        let mut typed = [fp; SLOTS];
        let mut next = arity;
        let mut constants = Vec::new();
        let mut stack = Vec::new();
        let mut steps = Vec::new();
        let expanded = inline(code, functions)?;
        let mut checked_vars = std::collections::HashMap::new();
        for op in expanded {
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
                I::Const(n) if next < SLOTS => {
                    if fp && n.unsigned_abs() > 1 << 53 {
                        return None;
                    }
                    typed[next] = false;
                    constants.push((next, if fp { (n as f64).to_bits() as i64 } else { n }));
                    stack.push(next);
                    next += 1;
                }
                I::Float(x) if fp && next < SLOTS && x.is_finite() => {
                    constants.push((next, x.to_bits() as i64));
                    stack.push(next);
                    next += 1;
                }
                I::Neg if next + 1 < SLOTS => {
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
                I::Add | I::Sub | I::Mul | I::Div if next < SLOTS => {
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
                        reuse_slots(&mut steps, &mut result);
                    }
                    if fp && !typed[result] {
                        return None;
                    }
                    if fp && engine.simd {
                        vectorize(&mut steps);
                    }
                    steps.push(Step::Jump(steps.len() + 1));
                    return Some(Self {
                        kernel: engine.kernel(&steps)?,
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

// Inline unary arithmetic leaves that consume their input exactly once.
// Keep the caller bytecode intact so bailout replays original diagnostics.
fn inline<'a>(code: &'a [I], functions: &'a crate::vm::Functions) -> Option<Vec<&'a I>> {
    let mut out = Vec::new();
    for op in code.iter().take(256) {
        if let I::Call(name, 1) = op {
            let callee = functions.entries.get(name)?;
            let [I::Load(0), rest @ .., I::Return] = callee.code.as_slice() else {
                return None;
            };
            if callee.arity != 1
                || rest.len() > 32
                || !rest.iter().all(|x| {
                    matches!(
                        x,
                        I::Const(_)
                            | I::Float(_)
                            | I::Neg
                            | I::Offset(_)
                            | I::Add
                            | I::Sub
                            | I::Mul
                            | I::Div
                    )
                })
            {
                return None;
            }
            out.extend(rest);
        } else {
            out.push(op);
        }
        if out.len() > 256 {
            return None;
        }
        if matches!(op, I::Return) {
            break;
        }
    }
    Some(out)
}

// Integer functions are straight-line SSA. Reuse the register or frame slot
// of a source at its final read. Float intermediates must remain observable.
fn reuse_slots(steps: &mut [Step], result: &mut usize) {
    let mut last = [0; SLOTS];
    last[*result] = steps.len() + 1;
    for (i, step) in steps.iter().enumerate() {
        let (Step::Add(_, a, Operand::Local(b))
        | Step::Sub(_, a, Operand::Local(b))
        | Step::Mul(_, a, Operand::Local(b))) = step
        else {
            return;
        };
        for &s in [a, b] {
            last[s] = last[s].max(i + 1);
        }
    }
    let mut slots: [usize; SLOTS] = std::array::from_fn(|i| i);
    for (i, step) in steps.iter_mut().enumerate() {
        let (Step::Add(d, a, Operand::Local(b))
        | Step::Sub(d, a, Operand::Local(b))
        | Step::Mul(d, a, Operand::Local(b))) = step
        else {
            unreachable!()
        };
        if last[*a] == i + 1 {
            slots[*d] = slots[*a];
        } else if last[*b] == i + 1 {
            slots[*d] = slots[*b];
        }
        *a = slots[*a];
        *b = slots[*b];
        *d = slots[*d];
    }
    *result = slots[*result];
}
