use super::Instruction as I;

// Validate all calls before removing unreachable code. No expression that can
// throw or have observable side effects is dropped on a reachable path.
pub(super) fn optimize(body: &mut Vec<I>) {
    let n = body.len();
    let mut live = vec![false; n];
    let mut targets = vec![false; n + 1];
    let mut pending = vec![0];
    while let Some(i) = pending.pop() {
        if i >= n || live[i] {
            continue;
        }
        live[i] = true;
        match body[i] {
            I::Return | I::Halt => continue,
            I::Jump(t) | I::JumpIfFalse(t) => {
                targets[t] = true;
                pending.push(t);
                if matches!(body[i], I::Jump(_)) {
                    continue;
                }
            }
            _ => {}
        }
        pending.push(i + 1);
    }
    let mut map = vec![0; n + 1];
    let mut out = Vec::with_capacity(n);
    let mut block = 0;
    for (i, mut op) in std::mem::take(body).into_iter().enumerate() {
        map[i] = out.len();
        if !live[i] {
            continue;
        }
        if targets[i] {
            block = out.len();
        }
        match &mut op {
            I::Submit(code) | I::Closure(_, _, code) => optimize(std::sync::Arc::make_mut(code)),
            I::Attempt(code) | I::Catch(_, code) => optimize(code),
            I::Match(arms) => {
                for arm in arms {
                    optimize(&mut arm.body)
                }
            }
            _ => {}
        }
        if let [.., I::Const(a), I::Const(b), I::Offset(_)] = &out[block..] {
            let result = match op {
                I::Add => a.checked_add(*b),
                I::Sub => a.checked_sub(*b),
                I::Mul => a.checked_mul(*b),
                I::Div => a.checked_div(*b),
                _ => None,
            };
            if let Some(value) = result {
                out.truncate(out.len() - 3);
                op = I::Const(value);
            }
        }
        out.push(op);
    }
    map[n] = out.len();
    for op in &mut out {
        if let I::Jump(t) | I::JumpIfFalse(t) = op {
            *t = map[*t];
        }
    }
    *body = out;
}
