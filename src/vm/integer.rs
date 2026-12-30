use crate::{compiler::Instruction as Op, value::Value};

// Execute a complete integer assignment or comparison directly on local slots.
// None leaves the frame untouched so the stack interpreter can handle other
// types, report the original error offset, or grow the frame for a new local.
#[inline]
pub(super) fn step(code: &[Op], pc: usize, locals: &mut [Value]) -> Option<usize> {
    use Op::*;
    let [Load(slot), rhs, Offset(_), op, tail @ ..] = &code[pc..] else {
        return None;
    };
    let Value::Int(mut left) = *locals.get(*slot)? else {
        return None;
    };
    let right = operand(rhs, locals)?;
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
        return Some(if pass { pc + 5 } else { *target });
    }
    left = arithmetic(left, op, right)?;
    let mut rest = tail;
    while let [rhs, Offset(_), op, more @ ..] = rest {
        left = arithmetic(left, op, operand(rhs, locals)?)?;
        rest = more;
    }
    let [Store(dst), ..] = rest else { return None };
    let Value::Int(dest) = locals.get_mut(*dst)? else {
        return None;
    };
    *dest = left;
    Some(code.len() - rest.len() + 1)
}

#[inline]
fn operand(op: &Op, locals: &[Value]) -> Option<i64> {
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
fn arithmetic(a: i64, op: &Op, b: i64) -> Option<i64> {
    match op {
        Op::Add => a.checked_add(b),
        Op::Sub => a.checked_sub(b),
        Op::Mul => a.checked_mul(b),
        Op::Div => a.checked_div(b),
        _ => None,
    }
}
