use crate::{compiler::Instruction as Op, value::Value};

// Execute a complete numeric assignment or comparison directly on local slots.
// None leaves the frame untouched so the stack interpreter can handle other
// types, report the original error offset, or grow the frame for a new local.
#[inline]
pub(super) fn step(code: &[Op], pc: usize, locals: &mut [Value]) -> Option<usize> {
    use Op::*;
    let [Load(slot), rhs, Offset(_), op, tail @ ..] = &code[pc..] else {
        return None;
    };
    match *locals.get(*slot)? {
        Value::Int(left) => finish(left, rhs, op, tail, locals, pc + 4),
        Value::Float(left) => finish(left, rhs, op, tail, locals, pc + 4),
        _ => None,
    }
}

// A chain may only commit after every operation has succeeded. In particular,
// a later Load of the destination must still see its original value.
#[inline]
fn finish<T: Scalar>(
    mut left: T,
    rhs: &Op,
    op: &Op,
    tail: &[Op],
    locals: &mut [Value],
    next: usize,
) -> Option<usize> {
    use Op::*;
    let right = T::operand(rhs, locals)?;
    if let [JumpIfFalse(target), ..] = tail {
        let pass = match op {
            Lt => left < right,
            Le => left <= right,
            Gt => left > right,
            Ge => left >= right,
            Eq => left == right,
            Ne => left != right,
            _ => return None,
        };
        return Some(if pass { next + 1 } else { *target });
    }
    left = left.arithmetic(op, right)?;
    let mut rest = tail;
    while let [rhs, Offset(_), op, more @ ..] = rest {
        left = left.arithmetic(op, T::operand(rhs, locals)?)?;
        rest = more;
    }
    let [Store(dst), ..] = rest else { return None };
    left.store(locals.get_mut(*dst)?)?;
    Some(next + (tail.len() - rest.len()) + 1)
}

trait Scalar: Copy + PartialOrd {
    fn operand(op: &Op, locals: &[Value]) -> Option<Self>;
    fn arithmetic(self, op: &Op, rhs: Self) -> Option<Self>;
    fn store(self, dest: &mut Value) -> Option<()>;
}

impl Scalar for i64 {
    #[inline]
    fn operand(op: &Op, locals: &[Value]) -> Option<Self> {
        match op {
            Op::Const(n) => Some(*n),
            Op::Load(i) => match locals.get(*i)? {
                Value::Int(n) => Some(*n),
                _ => None,
            },
            _ => None,
        }
    }

    #[inline]
    fn arithmetic(self, op: &Op, b: Self) -> Option<Self> {
        match op {
            Op::Add => self.checked_add(b),
            Op::Sub => self.checked_sub(b),
            Op::Mul => self.checked_mul(b),
            Op::Div => self.checked_div(b),
            _ => None,
        }
    }
    fn store(self, dest: &mut Value) -> Option<()> {
        let Value::Int(n) = dest else { return None };
        *n = self;
        Some(())
    }
}

impl Scalar for f64 {
    #[inline]
    fn operand(op: &Op, locals: &[Value]) -> Option<Self> {
        match op {
            Op::Float(n) => Some(*n),
            Op::Const(n) => Value::Int(*n).number().ok(),
            Op::Load(i) => locals.get(*i)?.number().ok(),
            _ => None,
        }
    }

    #[inline]
    fn arithmetic(self, op: &Op, rhs: Self) -> Option<Self> {
        let result = match op {
            Op::Add => self + rhs,
            Op::Sub => self - rhs,
            Op::Mul => self * rhs,
            Op::Div => self / rhs,
            _ => return None,
        };
        result.is_finite().then_some(result)
    }

    fn store(self, dest: &mut Value) -> Option<()> {
        let Value::Float(n) = dest else { return None };
        *n = self;
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Op::*;

    #[test]
    fn float_step_handles_a_chain_but_never_commits_failed_intermediates() {
        let mut ops = [
            Load(0),
            Float(2.0),
            Offset(3),
            Mul,
            Load(0),
            Offset(6),
            Add,
            Store(0),
        ];
        let mut locals = [Value::Float(1.5)];
        assert_eq!(step(&ops, 0, &mut locals), Some(8));
        assert!(matches!(locals[0], Value::Float(4.5)));
        ops[4] = Float(0.0);
        ops[6] = Div;
        assert_eq!(step(&ops, 0, &mut locals), None);
        assert!(matches!(locals[0], Value::Float(4.5)));
        ops[1] = Float(f64::MAX);
        ops[6] = Mul;
        assert_eq!(step(&ops, 0, &mut locals), None);
        assert!(matches!(locals[0], Value::Float(4.5)));
    }
}
