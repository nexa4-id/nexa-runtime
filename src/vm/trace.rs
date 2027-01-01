//! Lower straight-line integer updates and forward branches in a hot while
//! loop once. No calls, I/O, stack effects or writes to the VM on bailout.
use crate::{compiler::Instruction as I, value::Value};
const SLOTS: usize = 32;
const MAX_LEN: usize = 1024;
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Operand {
    Imm(i64),
    Local(usize),
}
impl Operand {
    fn parse(i: &I, locals: &[Value]) -> Option<Self> {
        match i {
            I::Const(n) => Some(Self::Imm(*n)),
            I::Load(s) => Some(Self::Local(slot(*s, locals)?)),
            _ => None,
        }
    }
    #[inline]
    fn get(self, r: &[i64; SLOTS]) -> i64 {
        match self {
            Self::Imm(n) => n,
            Self::Local(s) => r[s],
        }
    }
}
fn slot(s: usize, locals: &[Value]) -> Option<usize> {
    (s < SLOTS && matches!(locals.get(s), Some(Value::Int(_)))).then_some(s)
}
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Step {
    #[cfg(nexa_native)]
    Float(usize, usize, usize, Math),
    #[cfg(nexa_native)]
    Pair(usize, usize, usize, Math),
    Add(usize, usize, Operand),
    Sub(usize, usize, Operand),
    Mul(usize, usize, Operand),
    Div(usize, usize, Operand),
    AddDiv(usize, usize, usize, Operand),
    MulAdd(usize, usize, i64, i64),
    Branch(usize, Operand, Test, usize),
    Jump(usize),
}
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Test {
    Lt,
    Le,
    Gt,
    Ge,
    Eq,
    Ne,
}
impl Test {
    #[inline]
    fn passes(self, a: i64, b: i64) -> bool {
        match self {
            Self::Lt => a < b,
            Self::Le => a <= b,
            Self::Gt => a > b,
            Self::Ge => a >= b,
            Self::Eq => a == b,
            Self::Ne => a != b,
        }
    }
}

fn lower(code: &[I], start: usize, end: usize, locals: &[Value]) -> Option<Vec<Step>> {
    if start >= end || end - start > MAX_LEN {
        return None;
    }
    let mut steps = Vec::with_capacity((end - start) / 5 + 1);
    let mut offsets = vec![usize::MAX; end - start + 2];
    let mut pc = start;
    while pc < end {
        offsets[pc - start] = steps.len();
        let (step, width) = match &code[pc..end] {
            [I::Load(s), rhs, I::Offset(_), op, I::JumpIfFalse(to), ..] => {
                let test = match op {
                    I::Lt => Test::Lt,
                    I::Le => Test::Le,
                    I::Gt => Test::Gt,
                    I::Ge => Test::Ge,
                    I::Eq => Test::Eq,
                    I::Ne => Test::Ne,
                    _ => return None,
                };
                (
                    Step::Branch(slot(*s, locals)?, Operand::parse(rhs, locals)?, test, *to),
                    5,
                )
            }
            // Keep both operands live until checked division and addition succeed.
            [I::Load(a), I::Load(b), rhs, I::Offset(_), I::Div, I::Offset(_), I::Add, I::Store(d), ..] => {
                (
                    Step::AddDiv(
                        slot(*d, locals)?,
                        slot(*a, locals)?,
                        slot(*b, locals)?,
                        Operand::parse(rhs, locals)?,
                    ),
                    8,
                )
            }
            [I::Load(s), I::Const(a), I::Offset(_), I::Mul, I::Const(b), I::Offset(_), I::Add, I::Store(d), ..] => {
                (
                    Step::MulAdd(slot(*d, locals)?, slot(*s, locals)?, *a, *b),
                    8,
                )
            }
            [I::Load(s), rhs, I::Offset(_), op, I::Store(d), ..] => {
                let (d, s, b) = (
                    slot(*d, locals)?,
                    slot(*s, locals)?,
                    Operand::parse(rhs, locals)?,
                );
                (
                    match op {
                        I::Add => Step::Add(d, s, b),
                        I::Sub => Step::Sub(d, s, b),
                        I::Mul => Step::Mul(d, s, b),
                        I::Div => Step::Div(d, s, b),
                        _ => return None,
                    },
                    5,
                )
            }
            [I::Jump(to), ..] if *to > pc || *to == start => (Step::Jump(*to), 1),
            _ => return None,
        };
        steps.push(step);
        pc += width;
    }
    offsets[end - start] = 0; // Closing jump returns to the condition.
    offsets[end + 1 - start] = steps.len();
    for step in &mut steps {
        if let Step::Jump(to) | Step::Branch(_, _, _, to) = step {
            *to = *offsets.get(to.checked_sub(start)?)?;
            if *to == usize::MAX {
                return None;
            }
        }
    }
    Some(steps)
}

// One frame owns a single bytecode slice. Its repeated inner loop can reuse
// the compiled kernel without lowering, hashing or locking on each entry.
#[derive(Default)]
pub(super) struct LoopCache {
    #[cfg(nexa_native)]
    hot: Option<(usize, u32, std::sync::Arc<native::Kernel>)>,
}
impl LoopCache {
    pub(super) fn ready(&self, end: usize) -> bool {
        #[cfg(nexa_native)]
        return self.hot.as_ref().is_some_and(|(pc, _, _)| *pc == end);
        #[cfg(not(nexa_native))]
        {
            let _ = end;
            false
        }
    }
}

#[cfg(nexa_native)]
fn integer_slots(locals: &[Value]) -> u32 {
    locals
        .iter()
        .take(SLOTS)
        .enumerate()
        .fold(0, |mask, (i, v)| {
            if matches!(v, Value::Int(_)) {
                mask | (1u32 << i)
            } else {
                mask
            }
        })
}

pub(super) fn run(
    code: &[I],
    start: usize,
    end: usize,
    locals: &mut [Value],
    engine: Option<&Engine>,
    cache: &mut LoopCache,
) -> Option<usize> {
    #[cfg(nexa_native)]
    if let (Some(jit), Some((pc, mask, kernel))) = (engine, &cache.hot) {
        if *pc == end && *mask == integer_slots(locals) {
            let mut r = registers(locals);
            jit.hits.fetch_add(1, Relaxed);
            if !jit.invoke(kernel, &mut r) {
                return None;
            }
            commit(r, locals);
            return Some(end + 1);
        }
    }
    let Some(steps) = lower(code, start, end, locals) else {
        if let Some(jit) = engine {
            jit.fallback.fetch_add(1, Relaxed);
        }
        return None;
    };
    let mut r = registers(locals);
    #[cfg(all(nexa_native, target_arch = "x86_64"))]
    if let Some(jit) = engine.filter(|j| j.simd) {
        if vector_loop(&steps, &mut r).is_some() {
            jit.vector_loops.fetch_add(1, Relaxed);
            jit.completed.fetch_add(1, Relaxed);
            commit(r, locals);
            return Some(end + 1);
        }
    }
    // Keep the common counted loop's header and increment outside dispatch.
    // Only reduce a branch that skips exactly one update of the tested slot.
    if let Some(ok) = engine.and_then(|jit| jit.execute(&steps, &mut r, cache, end, locals)) {
        // On overflow discard the entire scratch frame. The stack interpreter
        // replays from the loop header and reports the exact operator offset.
        if !ok {
            return None;
        }
    } else if let Some(counted) = Counted::recognize(&steps) {
        counted.execute(&mut r)?;
    } else {
        let mut pc = 0;
        while let Some(&step) = steps.get(pc) {
            pc += 1;
            match step {
                Step::Add(d, s, b) => r[d] = r[s].checked_add(b.get(&r))?,
                Step::Sub(d, s, b) => r[d] = r[s].checked_sub(b.get(&r))?,
                Step::Mul(d, s, b) => r[d] = r[s].checked_mul(b.get(&r))?,
                Step::AddDiv(d, a, b, divisor) => {
                    r[d] = r[a].checked_add(r[b].checked_div(divisor.get(&r))?)?
                }
                Step::Div(d, s, b) => r[d] = r[s].checked_div(b.get(&r))?,
                Step::MulAdd(d, s, a, b) => r[d] = r[s].checked_mul(a)?.checked_add(b)?,
                Step::Branch(s, b, test, to) => {
                    if !test.passes(r[s], b.get(&r)) {
                        pc = to;
                        continue;
                    }
                }
                #[cfg(nexa_native)]
                Step::Float(..) | Step::Pair(..) => return None,
                Step::Jump(to) => {
                    pc = to;
                    continue;
                }
            }
            if pc == steps.len() {
                pc = 0
            }
        }
    }
    commit(r, locals);
    Some(end + 1)
}

fn registers(locals: &[Value]) -> [i64; SLOTS] {
    let mut r = [0i64; SLOTS];
    for (reg, value) in r.iter_mut().zip(locals) {
        if let Value::Int(n) = value {
            *reg = *n;
        }
    }
    r
}
fn commit(r: [i64; SLOTS], locals: &mut [Value]) {
    for (reg, value) in r.into_iter().zip(locals.iter_mut()) {
        if let Value::Int(n) = value {
            *n = reg
        }
    }
}

// A normalized list of conditional and unconditional affine assignments.
// Keep the induction variable visible for reads in the loop body.
struct Update {
    dst: usize,
    src: usize,
    factor: i64,
    delta: i64,
    guard: Option<(Test, i64)>,
}
struct Counted {
    counter: usize,
    limit: Operand,
    updates: Vec<Update>,
}
impl Counted {
    fn recognize(steps: &[Step]) -> Option<Self> {
        let [Step::Branch(counter, limit, Test::Lt, exit), body @ .., Step::Add(dst, src, Operand::Imm(1))] =
            steps
        else {
            return None;
        };
        if *exit != steps.len() || dst != counter || src != counter {
            return None;
        }
        let mut updates = Vec::new();
        let mut i = 0;
        while i < body.len() {
            let guard = match body[i] {
                Step::Branch(slot, Operand::Imm(n), test, to) if to == i + 3 => {
                    i += 1;
                    Some((slot, test, n))
                }
                _ => None,
            };
            let (d, s, a, b) = match *body.get(i)? {
                Step::Add(d, s, Operand::Imm(b)) => (d, s, 1, b),
                Step::Sub(d, s, Operand::Imm(b)) => (d, s, 1, b.checked_neg()?),
                Step::Mul(d, s, Operand::Imm(a)) => (d, s, a, 0),
                Step::MulAdd(d, s, a, b) => (d, s, a, b),
                _ => return None,
            };
            if d == *counter
                || matches!(limit,Operand::Local(n) if *n==d)
                || guard.is_some_and(|(slot, _, _)| slot != s)
            {
                return None;
            }
            updates.push(Update {
                dst: d,
                src: s,
                factor: a,
                delta: b,
                guard: guard.map(|(_, t, n)| (t, n)),
            });
            i += 1;
        }
        Some(Self {
            counter: *counter,
            limit: *limit,
            updates,
        })
    }
    fn execute(&self, r: &mut [i64; SLOTS]) -> Option<()> {
        let end = self.limit.get(r);
        while r[self.counter] < end {
            for u in &self.updates {
                let x = r[u.src];
                if u.guard.is_none_or(|(test, n)| test.passes(x, n)) {
                    r[u.dst] = x.checked_mul(u.factor)?.checked_add(u.delta)?;
                }
            }
            r[self.counter] += 1;
        }
        Some(())
    }
}

#[cfg(nexa_native)]
mod native;
#[cfg(nexa_native)]
#[derive(Clone, Copy, Hash, PartialEq, Eq)]
enum Math {
    Add,
    Sub,
    Mul,
    Div,
}
#[cfg(nexa_native)]
mod function;
#[cfg(all(nexa_native, target_arch = "x86_64"))]
pub(crate) use function::object_image;
#[cfg(nexa_native)]
pub(super) use function::Specializations;
#[cfg(not(nexa_native))]
#[derive(Default)]
pub(super) struct Specializations {}
#[cfg(not(nexa_native))]
impl Specializations {
    pub(super) fn call(
        &self,
        _: &Engine,
        _: &[I],
        _: &[Value],
        _: &crate::vm::Functions,
    ) -> Option<Value> {
        None
    }
}

use super::JitStats;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
#[cfg(nexa_native)]
type Cache = std::collections::HashMap<Vec<Step>, std::sync::Arc<native::Kernel>>;

#[derive(Default)]
pub(super) struct Engine {
    pub(super) simd: bool,
    #[cfg(nexa_native)]
    cache: std::sync::Mutex<Cache>,
    disk: Option<std::path::PathBuf>,
    disk_hits: AtomicUsize,
    disk_writes: AtomicUsize,
    disk_rejects: AtomicUsize,
    functions: AtomicUsize,
    floats: AtomicUsize,
    simd_pairs: AtomicUsize,
    vector_loops: AtomicUsize,
    compiled: AtomicUsize,
    hits: AtomicUsize,
    completed: AtomicUsize,
    bailouts: AtomicUsize,
    fallback: AtomicUsize,
}
impl Engine {
    pub(super) fn persistent(path: std::path::PathBuf) -> Self {
        Self {
            disk: Some(path),
            ..Default::default()
        }
    }
    pub(super) fn stats(&self) -> JitStats {
        let _ = &self.disk;
        JitStats {
            functions: self.functions.load(Relaxed),
            floats: self.floats.load(Relaxed),
            simd_pairs: self.simd_pairs.load(Relaxed),
            vector_loops: self.vector_loops.load(Relaxed),
            disk_hits: self.disk_hits.load(Relaxed),
            disk_writes: self.disk_writes.load(Relaxed),
            disk_rejects: self.disk_rejects.load(Relaxed),
            compiled: self.compiled.load(Relaxed),
            hits: self.hits.load(Relaxed),
            completed: self.completed.load(Relaxed),
            bailouts: self.bailouts.load(Relaxed),
            fallback: self.fallback.load(Relaxed),
        }
    }
    #[cfg(nexa_native)]
    fn invoke(&self, kernel: &native::Kernel, r: &mut [i64; SLOTS]) -> bool {
        let ok = kernel.execute(r);
        if ok { &self.completed } else { &self.bailouts }.fetch_add(1, Relaxed);
        ok
    }
    fn execute(
        &self,
        steps: &[Step],
        r: &mut [i64; SLOTS],
        cache: &mut LoopCache,
        end: usize,
        locals: &[Value],
    ) -> Option<bool> {
        #[cfg(nexa_native)]
        if let Some(kernel) = self.kernel(steps) {
            let ok = self.invoke(&kernel, r);
            if ok {
                cache.hot = Some((end, integer_slots(locals), kernel));
            }
            return Some(ok);
        }
        let _ = (steps, r, cache, end, locals);
        self.fallback.fetch_add(1, Relaxed);
        None
    }
    #[cfg(nexa_native)]
    fn kernel(&self, steps: &[Step]) -> Option<std::sync::Arc<native::Kernel>> {
        let mut cache = self.cache.lock().ok()?;
        if let Some(k) = cache.get(steps) {
            self.hits.fetch_add(1, Relaxed);
            return Some(k.clone());
        }
        if cache.len() >= 128 {
            return None;
        }
        let kernel = std::sync::Arc::new(native::Kernel::compile(steps, self)?);
        cache.insert(steps.to_owned(), kernel.clone());
        let pairs = steps.iter().filter(|s| matches!(s, Step::Pair(..))).count();
        self.simd_pairs.fetch_add(pairs, Relaxed);
        self.compiled.fetch_add(1, Relaxed);
        Some(kernel)
    }
}

// Pack two independent recurrences. Since each lane has a constant delta,
// endpoint checks prove that no intermediate signed addition can overflow.
#[cfg(all(nexa_native, target_arch = "x86_64"))]
fn vector_loop(steps: &[Step], r: &mut [i64; SLOTS]) -> Option<()> {
    use std::arch::x86_64::{_mm_add_epi64, _mm_set_epi64x, _mm_storeu_si128};
    let &[Step::Branch(i, limit, Test::Lt, 4), Step::Add(a, x, Operand::Imm(p)), Step::Add(b, y, Operand::Imm(q)), Step::Add(j, k, Operand::Imm(1))] =
        steps
    else {
        return None;
    };
    if i != j
        || j != k
        || a != x
        || b != y
        || a == b
        || i == a
        || i == b
        || matches!(limit,Operand::Local(n) if n==a || n==b || n==i)
    {
        return None;
    }
    let end = limit.get(r);
    let n = end.checked_sub(r[i])?;
    if n < 16 {
        return None;
    }
    for (d, v) in [(a, p), (b, q)] {
        i64::try_from(i128::from(r[d]) + i128::from(v) * i128::from(n)).ok()?;
    }
    let mut lanes = [0i64; 2];
    // SAFETY: SSE2 is baseline on x86-64. The unaligned store writes
    // exactly the two i64 elements of the output array.
    unsafe {
        let mut pair = _mm_set_epi64x(r[b], r[a]);
        let delta = _mm_set_epi64x(q, p);
        for _ in 0..n {
            pair = _mm_add_epi64(pair, delta);
        }
        _mm_storeu_si128(lanes.as_mut_ptr().cast(), pair);
    }
    r[a] = lanes[0];
    r[b] = lanes[1];
    r[i] = end;
    Some(())
}
