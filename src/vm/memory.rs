//! The value graph is acyclic. Aliases share immutable Arc allocations.
//! The profiler holds only weak references, including across VM teardown.
use super::{Instruction as I, Value};
use std::{
    collections::HashMap,
    sync::{Arc, Weak},
};

enum Probe {
    Text(Weak<str>),
    Data(Weak<serde_json::Value>),
    Closure(Weak<[Value]>),
}
impl Probe {
    fn live(&self) -> bool {
        match self {
            Self::Text(p) => p.strong_count() != 0,
            Self::Data(p) => p.strong_count() != 0,
            Self::Closure(p) => p.strong_count() != 0,
        }
    }
}
#[derive(Default)]
pub struct MemoryProfile {
    tracked: HashMap<usize, Probe>,
    pub observed: usize,
    pub peak_live: usize,
    pub early_releases: usize,
    pub task_sweeps: usize,
    pub reclaimed_tasks: usize,
    pub major_collections: usize,
    pub minor_collections: usize,
    pub promoted_tasks: usize,
    pub peak_pending: usize,
    pub heap_sweeps: usize,
    pub heap_minor: usize,
    pub heap_major: usize,
    pub promoted_roots: usize,
    pub released_roots: usize,
}
impl MemoryProfile {
    /// Counts of observed text, JSON and closure allocations still alive.
    pub fn live_by_kind(&self) -> [usize; 3] {
        let mut counts = [0; 3];
        for probe in self.tracked.values().filter(|p| p.live()) {
            counts[match probe {
                Probe::Text(_) => 0,
                Probe::Data(_) => 1,
                Probe::Closure(_) => 2,
            }] += 1;
        }
        counts
    }
    pub fn survivors(&self) -> usize {
        self.tracked.values().filter(|p| p.live()).count()
    }
    pub(super) fn observe(&mut self, v: &Value) {
        let (key, p) = match v {
            Value::Text(x) => (
                Arc::as_ptr(x) as *const () as usize,
                Probe::Text(Arc::downgrade(x)),
            ),
            Value::Data(x) => (Arc::as_ptr(x) as usize, Probe::Data(Arc::downgrade(x))),
            Value::Closure(_, _, x) => (
                Arc::as_ptr(x) as *const () as usize,
                Probe::Closure(Arc::downgrade(x)),
            ),
            _ => return,
        };
        if self.tracked.contains_key(&key) {
            return;
        }
        self.tracked.retain(|_, p| p.live());
        self.tracked.insert(key, p);
        self.observed += 1;
        self.peak_live = self.peak_live.max(self.tracked.len());
    }
}

// Examine only the tail of a function after its final back edge. Nested
// expression blocks share their parent's locals and must never clear them.
pub(super) fn last_use(code: &[I], pc: usize, slot: usize) -> bool {
    // Bound scanning cost for very large generated functions.
    if code.len() - pc > 128 || !matches!(code.last(), Some(I::Return)) {
        return false;
    }
    code[pc + 1..]
        .iter()
        .enumerate()
        .all(|(offset, op)| match op {
            I::Jump(t) | I::JumpIfFalse(t) => *t > pc + 1 + offset,
            I::Load(i)
            | I::Invoke(i, _)
            | I::Check {
                parameter: Some(i), ..
            } => *i != slot,
            I::Closure(n, ..) => *n <= slot,
            I::Submit(_) | I::Attempt(_) | I::Catch(..) | I::Match(_) => false,
            _ => true,
        })
}

// Worker expressions have no appended parameters. Omit unused trailing
// slots entirely, while keeping the full layout for nested scopes.
pub(super) fn worker_capture(locals: &[Value], body: &[I]) -> Vec<Value> {
    let mut end = 0;
    for op in body {
        match op {
            I::Load(i)
            | I::Invoke(i, _)
            | I::Check {
                parameter: Some(i), ..
            } => {
                end = end.max(i.saturating_add(1));
            }
            I::Closure(..) | I::Submit(_) | I::Attempt(_) | I::Catch(..) | I::Match(_) => {
                return capture(locals, body);
            }
            _ => {}
        }
    }
    capture(&locals[..end.min(locals.len())], body)
}

// Preserve indices for the compiler while avoiding retention of unused values.
pub(super) fn capture(locals: &[Value], body: &[I]) -> Vec<Value> {
    let mut out = vec![Value::Int(0); locals.len()];
    let mut copy = |i: usize| {
        if let Some(v) = locals.get(i) {
            out[i] = if matches!(v, Value::Task(_)) {
                Value::UnavailableTask
            } else {
                v.clone()
            };
        }
    };
    for op in body {
        match op {
            I::Load(i)
            | I::Invoke(i, _)
            | I::Check {
                parameter: Some(i), ..
            } => copy(*i),
            I::Closure(..) | I::Submit(_) | I::Attempt(_) | I::Catch(..) | I::Match(_) => {
                for i in 0..locals.len() {
                    copy(i);
                }
                break;
            }
            _ => {}
        }
    }
    out
}

#[test]
fn detects_retained_alias_and_collection() {
    let mut p = MemoryProfile::default();
    let data = Value::Text("shared".into());
    p.observe(&data);
    let other = data.clone();
    p.observe(&other);
    drop(data);
    assert_eq!((p.observed, p.survivors()), (1, 1));
    assert_eq!(p.live_by_kind(), [1, 0, 0]);
    drop(other);
    assert_eq!(p.live_by_kind(), [0; 3]);
    assert_eq!(p.survivors(), 0);
}

#[test]
fn worker_capture_omits_unused_tail_without_changing_slots() {
    let locals = vec![Value::Int(42); 256];
    assert!(worker_capture(&locals, &[I::Const(7)]).is_empty());
    let captured = worker_capture(&locals, &[I::Load(1)]);
    assert!(matches!(
        captured.as_slice(),
        [Value::Int(0), Value::Int(42)]
    ));
    assert_eq!(
        worker_capture(&locals, &[I::Attempt(vec![I::Load(255)])]).len(),
        256
    );
    assert_eq!(capture(&locals, &[I::Load(1)]).len(), 256);
}

// Young and mature roots are identified by frame slot, never by address.
// An overwrite demotes its slot even if an allocator reuses the same pointer.
// Values are immutable so there are no old-to-young mutations inside objects.
#[derive(Default)]
pub(super) struct Generations {
    mature: Vec<u64>,
    seen: Vec<u64>,
    paths: Vec<(usize, u64)>,
    ticks: u8,
    writes: u8,
    age: u8,
    scanned: bool,
}
impl Generations {
    pub(super) fn store(&mut self, slot: usize, value: &Value) -> bool {
        if let Some(bits) = self.mature.get_mut(slot / 64) {
            *bits &= !(1u64 << (slot % 64));
        }
        if heap(value) {
            self.writes += 1;
        }
        self.writes == 64
    }
    pub(super) fn back_edge(&mut self) -> bool {
        self.ticks += 1;
        self.ticks == 16
    }
    pub(super) fn collect(
        &mut self,
        code: &[I],
        start: usize,
        locals: &mut [Value],
        mut profile: Option<&mut MemoryProfile>,
    ) {
        self.ticks = 0;
        // Immutable values cannot gain young children. After the initial
        // scan, only a heap store introduces a new nursery candidate.
        let unchanged = self.scanned && self.writes == 0;
        self.writes = 0;
        if !matches!(code.last(), Some(I::Return)) || code.len() > 4096 {
            return;
        }
        self.age = (self.age + 1) % 8;
        let major = self.age == 0;
        if let Some(p) = profile.as_deref_mut() {
            if major {
                p.heap_major += 1;
            } else {
                p.heap_minor += 1;
            }
        }
        if unchanged && !major {
            return;
        }
        self.scanned = true;
        for (index, page) in locals.chunks_mut(64).enumerate() {
            let prior = self.mature.get(index).copied().unwrap_or(0);
            let mut mask = 0;
            for (slot, value) in page.iter().enumerate() {
                if heap(value) {
                    mask |= 1u64 << slot;
                }
            }
            let candidates = if major { mask } else { mask & !prior };
            if candidates == 0 {
                continue;
            }
            let dead = unreachable(
                code,
                start,
                index * 64,
                candidates,
                &mut self.seen,
                &mut self.paths,
            );
            let survivors = mask & !dead;
            if self.mature.len() <= index {
                self.mature.resize(index + 1, 0);
            }
            self.mature[index] = survivors;
            if let Some(p) = profile.as_deref_mut() {
                p.heap_sweeps += 1;
                p.promoted_roots += (survivors & !prior).count_ones() as usize;
                p.released_roots += dead.count_ones() as usize;
            }
            let mut bits = dead;
            while bits != 0 {
                page[bits.trailing_zeros() as usize] = Value::Int(0);
                bits &= bits - 1;
            }
        }
    }
}
fn heap(value: &Value) -> bool {
    matches!(value, Value::Data(_) | Value::Text(_) | Value::Closure(..))
}

// At a loop header, follow both successors of every conditional. An assignment
// kills the previous root on that path. Shared nested bytecode and debug hooks
// can inspect locals, so retain every candidate that reaches them.
fn unreachable(
    code: &[I],
    start: usize,
    base: usize,
    mut dead: u64,
    seen: &mut Vec<u64>,
    paths: &mut Vec<(usize, u64)>,
) -> u64 {
    seen.clear();
    seen.resize(code.len(), 0);
    paths.clear();
    paths.push((start, dead));
    let bit = |s: usize| {
        if (base..base + 64).contains(&s) {
            1u64 << (s - base)
        } else {
            0
        }
    };
    while let Some((mut pc, mut pending)) = paths.pop() {
        while let Some(op) = code.get(pc) {
            pending &= dead & !seen[pc];
            if pending == 0 {
                break;
            }
            seen[pc] |= pending;
            match *op {
                I::Store(s) | I::Reassign(s) => pending &= !bit(s),
                I::Load(s)
                | I::Invoke(s, _)
                | I::Check {
                    parameter: Some(s), ..
                } => dead &= !(pending & bit(s)),
                I::JumpIfFalse(to) => paths.push((to, pending)),
                I::Jump(to) => {
                    pc = to;
                    continue;
                }
                I::Return | I::Halt => break,
                I::Attempt(_)
                | I::Catch(..)
                | I::Submit(_)
                | I::Match(_)
                | I::Closure(..)
                | I::Breakpoint(..) => {
                    dead &= !pending;
                    break;
                }
                _ => {}
            }
            pc += 1;
        }
    }
    dead
}
