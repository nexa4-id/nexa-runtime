//! Gradual type checking over reachable bytecode. Unknown inputs retain VM guards.
use super::{HashMap, Instruction as I};
use crate::value::Value;
use std::{fmt, sync::Arc};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Type {
    Any,
    Int,
    Float,
    Bool,
    String,
    Array,
    List(Arc<Type>),
    RecordType(Arc<Record>),
    Object(Name, Vec<Name>),
    Mixed,
    Map,
    Task,
    Closure,
    Null,
    Var(usize),
    Numeric(usize),
    Scalar(usize),
    Callable(Arc<[Type]>, Arc<Type>),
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
    fn scalar(&self) -> bool {
        self.numeric() || matches!(self, String | Bool | Scalar(_))
    }
    fn numeric(&self) -> bool {
        matches!(self, Int | Float | Numeric(_))
    }
    fn element_union(&self, other: &Type) -> Type {
        match (self, other) {
            (Any, x) | (x, Any) => x.clone(),
            (List(a), List(b)) => List(a.element_union(b).into()),
            _ if self == other => self.clone(),
            _ => Mixed,
        }
    }
    fn join(&self, other: &Self) -> Self {
        if self == other {
            self.clone()
        } else {
            Any
        }
    }
}
impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Object(name, _) => write!(f, "{name}"),
            List(t) => write!(f, "array<{t}>"),
            RecordType(r) => {
                write!(f, "{}", r.name)?;
                if !r.args.is_empty() {
                    write!(f, "<")?;
                    for (i, arg) in r.args.iter().enumerate() {
                        if i > 0 {
                            write!(f, ", ")?;
                        }
                        write!(f, "{arg}")?;
                    }
                    write!(f, ">")?;
                }
                Ok(())
            }
            Callable(..) => write!(f, "typed closure"),
            Scalar(i) => write!(f, "scalar parameter #{}", i + 1),
            Numeric(i) => write!(f, "numeric parameter #{}", i + 1),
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    name: Name,
    args: Vec<Type>,
    fields: Arc<Vec<(Name, Type)>>,
}
impl Record {
    pub fn resolved_fields(&self) -> impl Iterator<Item = (&str, Type)> {
        self.fields
            .iter()
            .map(|(name, ty)| (name.as_str(), ty.substitute(&self.args)))
    }
    fn field(&self, key: &str) -> Option<Type> {
        self.fields
            .iter()
            .find(|(s, _)| s == key)
            .map(|(_, ty)| ty.substitute(&self.args))
    }
}
impl Type {
    pub(super) fn record(name: &str, variables: &[Type], fields: &[Name], types: &[Type]) -> Self {
        RecordType(Arc::new(Record {
            name: name.into(),
            args: variables.to_vec(),
            fields: Arc::new(fields.iter().cloned().zip(types.iter().cloned()).collect()),
        }))
    }
    pub(super) fn uses(&self, index: usize) -> bool {
        match self {
            Var(i) | Numeric(i) | Scalar(i) => *i == index,
            List(t) => t.uses(index),
            RecordType(r) => r.args.iter().any(|a| a.uses(index)),
            _ => false,
        }
    }
    pub(super) fn instantiate(&self, args: &[Type]) -> Result<Type, Name> {
        let RecordType(r) = self else {
            return Err("expected record".into());
        };
        if args.len() != r.args.len() {
            return Err(format!(
                "'{}' expects {} type arguments, got {}",
                r.name,
                r.args.len(),
                args.len()
            ));
        }
        for (template, arg) in r.args.iter().zip(args) {
            if matches!(template, Scalar(_)) && !arg.scalar() {
                return Err(format!("'{}' requires scalar, got {arg}", r.name));
            }
            if matches!(template, Numeric(_)) && !arg.numeric() {
                return Err(format!("'{}' requires number, got {arg}", r.name));
            }
        }
        Ok(self.substitute(args))
    }
    fn substitute(&self, args: &[Type]) -> Type {
        match self {
            Var(i) | Numeric(i) | Scalar(i) => args.get(*i).cloned().unwrap_or(Any),
            List(elem) => List(Arc::new(elem.substitute(args))),
            RecordType(r) => RecordType(Arc::new(Record {
                name: r.name.clone(),
                args: r.args.iter().map(|t| t.substitute(args)).collect(),
                fields: r.fields.clone(),
            })),
            other => other.clone(),
        }
    }
    pub(crate) fn guard(
        &self,
        value: &Value,
        bindings: &mut HashMap<usize, Type>,
        parameter: bool,
        label: &str,
    ) -> Result<(), Name> {
        if let Value::Data(data) = value {
            return self.guard_json(data, bindings, parameter, label);
        }
        self.guard_kind(Type::of(value), bindings, parameter, label)
    }
    fn guard_kind(
        &self,
        actual: Type,
        bindings: &mut HashMap<usize, Type>,
        parameter: bool,
        label: &str,
    ) -> Result<(), Name> {
        if *self == Any {
            return Ok(());
        }
        if matches!(self, Scalar(_)) && !actual.scalar() {
            return Err(format!("type error: {label} expects scalar, got {actual}"));
        }
        if matches!(self, Numeric(_)) && !actual.numeric() {
            return Err(format!("type error: {label} expects number, got {actual}"));
        }
        let required = if let Var(i) | Numeric(i) | Scalar(i) = self {
            if parameter {
                bindings.entry(*i).or_insert_with(|| actual.clone());
            }
            bindings
                .get(i)
                .ok_or_else(|| format!("cannot infer type for {label} from empty input"))?
        } else {
            self
        };
        if required != &actual {
            return Err(format!(
                "type error: {label} expects {required}, got {actual}"
            ));
        }
        Ok(())
    }
    fn guard_json(
        &self,
        data: &serde_json::Value,
        bindings: &mut HashMap<usize, Type>,
        parameter: bool,
        label: &str,
    ) -> Result<(), Name> {
        use serde_json::Value as J;
        match (self, data) {
            (List(t), J::Array(items)) => {
                for (index, item) in items.iter().enumerate() {
                    t.guard_json(item, bindings, parameter, label)
                        .map_err(|e| format!("{e} at index {index}"))?;
                }
                Ok(())
            }
            (Object(name, tags), J::Object(fields)) => {
                if fields
                    .get("__class")
                    .and_then(J::as_str)
                    .is_some_and(|t| tags.iter().any(|s| s == t))
                {
                    Ok(())
                } else {
                    Err(format!("expected instance of {name}"))
                }
            }
            (RecordType(r), J::Object(fields)) => {
                for (name, ty) in r.fields.iter() {
                    let item = fields
                        .get(name)
                        .ok_or_else(|| format!("type error: {label} missing field '{name}'"))?;
                    ty.substitute(&r.args)
                        .guard_json(item, bindings, parameter, name)?;
                }
                Ok(())
            }
            _ => self.guard_kind(
                match data {
                    J::Array(_) => Array,
                    J::Object(_) => Map,
                    J::String(_) => String,
                    J::Bool(_) => Bool,
                    J::Number(n) if n.is_i64() => Int,
                    J::Number(n) if n.is_f64() => Float,
                    J::Number(_) => return Err("integer outside signed range".into()),
                    J::Null => Null,
                },
                bindings,
                parameter,
                label,
            ),
        }
    }
}

// A missing type is deferred to the runtime. Declared type parameters are
// rigid in a function body, but freshly bound at each constructor or call.
fn unify(
    expected: &Type,
    actual: &Type,
    bindings: &mut Option<Vec<Type>>,
    context: &str,
) -> Result<(), Name> {
    if *expected == Any || *actual == Any {
        return Ok(());
    }
    match (expected, actual) {
        (Object(_, tags), Object(name, _)) if tags.contains(name) => return Ok(()),
        (Object(..), Map) | (Map, Object(..)) => return Ok(()),
        (List(a), List(b)) => return unify(a, b, bindings, context),
        (List(_), Array) | (Array, List(_)) | (Map, RecordType(_)) | (RecordType(_), Map) => {
            return Ok(())
        }
        (RecordType(a), RecordType(b)) if a.name == b.name => {
            for (x, y) in a.args.iter().zip(&b.args) {
                unify(x, y, bindings, context)?;
            }
            return Ok(());
        }
        (Closure, Callable(..)) | (Callable(..), Closure) => return Ok(()),
        (Scalar(_), _) if !actual.scalar() => {
            return Err(format!("{context} expects scalar, got {actual}"))
        }
        (Numeric(_), _) if !actual.numeric() => {
            return Err(format!("{context} expects number, got {actual}"))
        }
        (Var(i) | Numeric(i) | Scalar(i), _) if bindings.is_some() && *actual != Mixed => {
            let slots = bindings.as_mut().unwrap();
            if slots.len() <= *i {
                slots.resize(*i + 1, Any);
            }
            if slots[*i] == Any {
                slots[*i] = actual.clone();
                return Ok(());
            }
            return unify(&slots[*i], actual, &mut None, context);
        }
        _ => {}
    }
    if expected == actual {
        Ok(())
    } else {
        Err(format!("{context} expects {expected}, got {actual}"))
    }
}
fn compatible(expected: &Type, actual: &Type, context: &str) -> Result<(), Name> {
    unify(expected, actual, &mut None, context)
}
fn call(
    name: &str,
    args: &[Type],
    table: &Table,
    key: Option<&str>,
    strict: bool,
) -> Result<Type, Name> {
    let Some(sig) = table.get(name) else {
        if matches!(name, "get" | "std.array.get" | "std.map.get") {
            match args.first() {
                Some(List(element)) => return Ok((**element).clone()),
                Some(RecordType(r)) if key.is_some() => {
                    let field = key.unwrap();
                    return match r.field(field) {
                        Some(t) => Ok(t),
                        None if strict => Err(format!("unknown field '{field}' on {}", r.name)),
                        None => Ok(Any),
                    };
                }
                _ => {}
            }
        }
        if let ("std.array.append" | "append", [List(elem), item]) = (name, args) {
            return Ok(List(elem.element_union(item).into()));
        }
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
    let mut bound = Some(Vec::new());
    for (pos, (param, actual)) in sig.params.iter().zip(args).enumerate() {
        unify(
            param,
            actual,
            &mut bound,
            &format!("'{name}' argument {}", pos + 1),
        )?;
    }
    Ok(sig.result.substitute(&bound.unwrap()))
}

fn binary(op: &I, a: Type, b: Type, strict: bool) -> Result<Type, Name> {
    if matches!(a, Any) || matches!(b, Any) {
        return Ok(Any);
    }
    let numeric = a.numeric() && b.numeric();
    if numeric {
        return Ok(match op {
            I::Add | I::Sub | I::Mul | I::Div => {
                if a == b || b == Int {
                    a
                } else if a == Int {
                    b
                } else if a == Float || b == Float {
                    Float
                } else {
                    Any
                }
            }
            _ => Bool,
        });
    }
    if a == String && b == String && matches!(op, I::Add) {
        return Ok(String);
    }
    if a == b && matches!(a, Bool | String | Scalar(_)) && matches!(op, I::Eq | I::Ne) {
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
                        let next = ty.join(locals.get(slot).unwrap_or(&Any));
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
                I::Offset(_) | I::Breakpoint(..) => continue,
                I::Array(n) => {
                    let start = stack.len() - n;
                    let mut elem = Any;
                    for item in &stack[start..] {
                        elem = elem.element_union(item);
                        if elem == Mixed {
                            break;
                        }
                    }
                    stack.truncate(start);
                    List(elem.into())
                }
                I::Load(s) => locals.get(*s).cloned().unwrap_or(Any),
                I::Store(s) | I::Reassign(s) => {
                    let val = stack.pop().unwrap_or(Any);
                    if strict && matches!(op, I::Reassign(_)) {
                        compatible(locals.get(*s).unwrap_or(&Any), &val, "reassignment")?;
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
                        compatible(expected, actual, label)?;
                        *actual = expected.clone();
                    }
                    continue;
                }
                I::Call(name, n) => {
                    let start = stack.len() - n;
                    let key = match pc.checked_sub(2).and_then(|i| code.get(i)) {
                        Some(I::Text(key)) => Some(key.as_str()),
                        _ => None,
                    };
                    let ret = call(name, &stack[start..], table, key, strict)?;
                    stack.truncate(start);
                    ret
                }
                I::Invoke(s, n) if matches!(locals.get(*s), Some(Callable(..))) => {
                    let Callable(params, ret) = &locals[*s] else {
                        unreachable!()
                    };
                    if *n != params.len() {
                        return Err(format!(
                            "closure expects {} arguments, got {n}",
                            params.len()
                        ));
                    }
                    let start = stack.len() - n;
                    for (p, a) in params.iter().zip(&stack[start..]) {
                        compatible(p, a, "closure argument")?;
                    }
                    stack.truncate(start);
                    (**ret).clone()
                }
                I::Invoke(s, n) => {
                    if strict {
                        compatible(&Closure, locals.get(*s).unwrap_or(&Any), "call")?;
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
                    returned =
                        Some(returned.map_or_else(|| result.clone(), |prev| prev.join(&result)));
                    break;
                }
                I::Wait => {
                    let x = stack.pop().unwrap_or(Any);
                    if strict {
                        compatible(&Task, &x, "await")?;
                    }
                    Any
                }
                I::Submit(body) => {
                    analyze(body, &locals, table, strict)?;
                    Task
                }
                I::Catch(slot, body) => {
                    stack.pop();
                    let mut scope = locals.clone();
                    scope.resize(*slot, Any);
                    scope.push(String);
                    analyze(body, &scope, table, strict)?;
                    Any
                }
                I::Attempt(body) => {
                    analyze(body, &locals, table, strict)?;
                    Map
                }
                I::Variant(_) => {
                    stack.pop();
                    Map
                }
                I::Match(arms) => {
                    stack.pop();
                    let mut combined: Option<Type> = None;
                    for arm in arms {
                        let mut scope = locals.clone();
                        if let Some((slot, ty)) = &arm.binding {
                            scope.resize(*slot, Any);
                            scope.push(ty.clone());
                        }
                        let ty = analyze(&arm.body, &scope, table, strict)?;
                        combined = Some(if let Some(prev) = combined {
                            prev.join(&ty)
                        } else {
                            ty
                        });
                    }
                    combined.unwrap_or(Any)
                }
                I::Closure(captures, arity, body) => {
                    let mut scope = locals.clone();
                    scope.resize(*captures, Any);
                    scope.resize(captures + arity, Any);
                    let mut annotated = false;
                    for instruction in body.iter() {
                        if let I::Check {
                            expected,
                            parameter,
                            label,
                        } = instruction
                        {
                            if let Some(i) = parameter {
                                scope[*i] = expected.clone();
                                annotated = true;
                            } else if label == "closure return" {
                                annotated = true;
                            }
                        }
                    }
                    let ret = analyze(body, &scope, table, strict || annotated)?;
                    if annotated {
                        Callable(scope[*captures..].to_vec().into(), Arc::new(ret))
                    } else {
                        Closure
                    }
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
