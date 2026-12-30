//! Gradual type checking over reachable bytecode. Unknown inputs retain VM guards.
use super::{HashMap, Instruction as I};
use crate::value::Value;
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    Any,
    Int,
    Float,
    Bool,
    String,
    Array,
    Map,
    Task,
    Closure,
    Null,
    Var(usize),
}
use Type::*;
impl Type {
    pub(super) fn named(s: &str) -> Option<Self> {
        Some(match s {
            "int" => Int,
            "float" => Float,
            "bool" => Bool,
            "string" => String,
            "array" => Array,
            "map" => Map,
            "task" => Task,
            "closure" => Closure,
            "null" => Null,
            _ => return None,
        })
    }
    pub(crate) fn of(v: &Value) -> Self {
        match v {
            Value::Int(_) => Int,
            Value::Float(_) => Float,
            Value::Bool(_) => Bool,
            Value::Text(_) => String,
            Value::Closure(..) => Closure,
            Value::Task(_) | Value::UnavailableTask => Task,
            Value::Data(x) if x.is_array() => Array,
            Value::Data(x) if x.is_object() => Map,
            Value::Data(_) => Null,
        }
    }
    fn join(self, other: Self) -> Self {
        if self == other {
            self
        } else {
            Any
        }
    }
}
impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Var(i) => write!(f, "type parameter #{}", i + 1),
            _ => write!(f, "{}", format!("{self:?}").to_ascii_lowercase()),
        }
    }
}
type Name = std::string::String;
pub(super) struct Signature {
    pub params: Vec<Type>,
    pub result: Type,
}
type Table = HashMap<Name, Signature>;

fn compatible(expected: Type, actual: Type, context: &str) -> Result<(), Name> {
    if expected != Any && actual != Any && expected != actual {
        return Err(format!("{context} expects {expected}, got {actual}"));
    }
    Ok(())
}
fn call(name: &str, args: &[Type], table: &Table) -> Result<Type, Name> {
    let Some(sig) = table.get(name) else {
        return Ok(match name {
            "len" | "std.text.len" | "std.array.len" | "std.map.len" | "std.convert.int" => Int,
            "str" | "std.json.stringify" | "json_stringify" | "std.convert.string" => String,
            "std.convert.float" | "std.math.dot" | "std.math.sqrt" | "std.math.sigmoid" | "dot"
            | "sigmoid" => Float,
            "std.map.empty" | "std.map.put" | "map" | "put" => Map,
            "std.array.append" | "append" | "std.math.multiply" => Array,
            s if s.starts_with("std.tensor.")
                || s.starts_with("std.ai.")
                || s == "std.data.column" =>
            {
                Array
            }
            _ => Any,
        });
    };
    // Each call has an independent substitution. A caller's Var is rigid,
    // even if its numeric index is the same as the callee's parameter.
    let mut bound = HashMap::new();
    for (pos, (&param, &actual)) in sig.params.iter().zip(args).enumerate() {
        if actual == Any {
            continue;
        }
        let expected = match param {
            Var(i) => *bound.entry(i).or_insert(actual),
            _ => param,
        };
        if expected != Any && expected != actual {
            return Err(format!(
                "'{name}' argument {} expects {expected}, got {actual}",
                pos + 1
            ));
        }
    }
    Ok(match sig.result {
        Var(i) => bound.get(&i).copied().unwrap_or(Any),
        other => other,
    })
}

fn binary(op: &I, a: Type, b: Type, strict: bool) -> Result<Type, Name> {
    if matches!(a, Any) || matches!(b, Any) {
        return Ok(Any);
    }
    let numeric = matches!(a, Int | Float) && matches!(b, Int | Float);
    if numeric {
        return Ok(match op {
            I::Add | I::Sub | I::Mul | I::Div if a == Int && b == Int => Int,
            I::Add | I::Sub | I::Mul | I::Div => Float,
            _ => Bool,
        });
    }
    if a == String && b == String && matches!(op, I::Add) {
        return Ok(String);
    }
    if a == b && matches!(a, Bool | String) && matches!(op, I::Eq | I::Ne) {
        return Ok(Bool);
    }
    if strict || matches!(a, Var(_)) || matches!(b, Var(_)) {
        return Err(format!("invalid operands for {op:?}: {a} and {b}"));
    }
    Ok(Any)
}

// Jumps occur only at statement boundaries with an empty evaluation stack.
// Keep states at joins, widening conflicting locals to Any on back edges.
fn analyze(code: &[I], params: &[Type], table: &Table, strict: bool) -> Result<Type, Name> {
    let mut joins = HashMap::<usize, Vec<Type>>::new();
    for op in code {
        if let I::Jump(t) | I::JumpIfFalse(t) = op {
            joins.insert(*t, Vec::new());
        }
    }
    let mut seen = std::collections::HashSet::new();
    let mut pending = vec![(0, params.to_vec())];
    let mut returned: Option<Type> = None;
    while let Some((mut pc, mut locals)) = pending.pop() {
        let mut stack = Vec::<Type>::new();
        while let Some(op) = code.get(pc) {
            if let Some(prev) = joins.get_mut(&pc) {
                if seen.insert(pc) {
                    prev.clone_from(&locals);
                } else {
                    let mut changed = false;
                    for (slot, ty) in prev.iter_mut().enumerate() {
                        let next = ty.join(*locals.get(slot).unwrap_or(&Any));
                        changed |= next != *ty;
                        *ty = next;
                    }
                    if !changed {
                        break;
                    }
                    locals.clone_from(prev);
                }
            }
            pc += 1;
            let ty = match op {
                I::Const(_) => Int,
                I::Float(_) => Float,
                I::Text(_) => String,
                I::Bool(_) => Bool,
                I::Offset(_) => continue,
                I::Array(n) => {
                    stack.truncate(stack.len() - n);
                    Array
                }
                I::Load(s) => *locals.get(*s).unwrap_or(&Any),
                I::Store(s) | I::Reassign(s) => {
                    let val = stack.pop().unwrap_or(Any);
                    if strict && matches!(op, I::Reassign(_)) {
                        compatible(*locals.get(*s).unwrap_or(&Any), val, "reassignment")?;
                    }
                    if *s >= locals.len() {
                        locals.resize(*s + 1, Any);
                    }
                    locals[*s] = val;
                    continue;
                }
                I::Check {
                    expected,
                    parameter,
                    label,
                } => {
                    if parameter.is_none() {
                        let actual = stack.last_mut().ok_or("missing checked value")?;
                        compatible(*expected, *actual, label)?;
                        *actual = *expected;
                    }
                    continue;
                }
                I::Call(name, n) => {
                    let start = stack.len() - n;
                    let ret = call(name, &stack[start..], table)?;
                    stack.truncate(start);
                    ret
                }
                I::Invoke(s, n) => {
                    if strict {
                        compatible(Closure, *locals.get(*s).unwrap_or(&Any), "call")?;
                    }
                    stack.truncate(stack.len() - n);
                    Any
                }
                I::Neg => {
                    let x = stack.pop().unwrap_or(Any);
                    binary(&I::Sub, Int, x, strict)?
                }
                I::Add
                | I::Sub
                | I::Mul
                | I::Div
                | I::Lt
                | I::Le
                | I::Gt
                | I::Ge
                | I::Eq
                | I::Ne => {
                    let b = stack.pop().unwrap_or(Any);
                    let a = stack.pop().unwrap_or(Any);
                    binary(op, a, b, strict)?
                }
                I::Jump(t) => {
                    pc = *t;
                    continue;
                }
                I::JumpIfFalse(t) => {
                    let cond = stack.pop().unwrap_or(Any);
                    if strict && !matches!(cond, Any | Int | Bool) {
                        return Err(format!("condition expects bool or int, got {cond}"));
                    }
                    pending.push((*t, locals.clone()));
                    continue;
                }
                I::Print | I::Pop => {
                    stack.pop();
                    continue;
                }
                I::Return | I::Halt => {
                    let result = stack.pop().unwrap_or(Any);
                    returned = Some(returned.map_or(result, |prev| prev.join(result)));
                    break;
                }
                I::Wait => {
                    let x = stack.pop().unwrap_or(Any);
                    if strict {
                        compatible(Task, x, "await")?;
                    }
                    Any
                }
                I::Submit(body) | I::Attempt(body) => {
                    analyze(body, &locals, table, strict)?;
                    if matches!(op, I::Submit(_)) {
                        Task
                    } else {
                        Map
                    }
                }
                I::Closure(captures, arity, body) => {
                    let mut scope = locals.clone();
                    scope.resize(*captures, Any);
                    scope.resize(captures + arity, Any);
                    analyze(body, &scope, table, strict)?;
                    Closure
                }
                I::DefineFunction(..) => continue,
            };
            stack.push(ty);
        }
    }
    Ok(returned.unwrap_or(Any))
}

pub(super) fn check(definitions: &[I], table: &mut Table, strict: bool) -> Result<(), Name> {
    // Bound inference across forward references. Unresolved recursion is dynamic.
    for _ in 0..=definitions.len().min(16) {
        let mut changed = false;
        for def in definitions {
            let I::DefineFunction(name, _, body) = def else {
                continue;
            };
            let Some(sig) = table.get(name) else { continue };
            let typed = body.iter().any(|i| matches!(i, I::Check { .. }));
            let ret = analyze(body, &sig.params, table, strict || typed)
                .map_err(|e| format!("type error in '{name}': {e}"))?;
            if sig.result == Any && ret != Any {
                table.get_mut(name).unwrap().result = ret;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    Ok(())
}
