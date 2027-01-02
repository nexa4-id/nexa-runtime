mod scientific;
mod vector;
use crate::value::Value as V;
use serde_json::Value as J;
pub const BUILTINS: &[(&str, usize)] = &[
    ("std.text.trim", 1),
    ("std.text.lower", 1),
    ("std.text.upper", 1),
    ("std.text.contains", 2),
    ("std.text.starts_with", 2),
    ("std.text.ends_with", 2),
    ("std.text.replace", 3),
    ("std.text.split", 2),
    ("std.text.join", 2),
    ("std.text.slice", 3),
    ("std.text.utf8", 1),
    ("std.text.len", 1),
    ("std.math.abs", 1),
    ("std.math.sqrt", 1),
    ("std.math.floor", 1),
    ("std.math.ceil", 1),
    ("std.math.round", 1),
    ("std.math.min", 2),
    ("std.math.max", 2),
    ("std.math.pow", 2),
    ("std.math.dot", 2),
    ("std.tensor.matmul", 2),
    ("std.tensor.dense_relu", 3),
    ("std.tensor.transpose", 1),
    ("std.tensor.shape", 1),
    ("std.ai.softmax", 1),
    ("std.ai.cross_entropy", 2),
    ("std.ai.grad", 2),
    ("std.ai.dense", 3),
    ("std.ai.mse_gradient", 3),
    ("std.data.column", 2),
    ("std.math.multiply", 2),
    ("std.math.sigmoid", 1),
    ("std.array.len", 1),
    ("std.array.append", 2),
    ("std.array.get", 2),
    ("std.array.slice", 3),
    ("std.array.reverse", 1),
    ("std.array.sum", 1),
    ("std.map.empty", 0),
    ("std.map.put", 3),
    ("std.map.get", 2),
    ("std.map.has", 2),
    ("std.map.keys", 1),
    ("std.map.values", 1),
    ("std.map.len", 1),
    ("std.json.parse", 1),
    ("std.json.stringify", 1),
    ("std.json.is_null", 1),
    ("std.convert.int", 1),
    ("std.convert.float", 1),
    ("std.convert.string", 1),
    ("map", 0),
    ("put", 3),
    ("get", 2),
    ("len", 1),
    ("append", 2),
    ("json_parse", 1),
    ("json_stringify", 1),
    ("dot", 2),
    ("sigmoid", 1),
    ("input", 0),
    ("str", 1),
];

impl V {
    pub fn number(&self) -> Result<f64, String> {
        match self {
            Self::Int(i) if i.unsigned_abs() <= 1 << 53 => Ok(*i as f64),
            Self::Float(n) => Ok(*n),
            _ => Err("expected a number representable as f64".into()),
        }
    }
    pub fn finite(n: f64) -> Result<Self, String> {
        if n.is_finite() {
            Ok(Self::Float(n))
        } else {
            Err("float overflow or division by zero".into())
        }
    }
    pub fn json(self) -> Result<J, String> {
        match self {
            Self::Text(s) => Ok(J::String(s.to_string())),
            Self::Int(n) => Ok(n.into()),
            Self::Bool(b) => Ok(b.into()),
            Self::Float(f) => Ok(f.into()),
            Self::Data(d) => Ok(std::sync::Arc::unwrap_or_clone(d)),
            Self::Closure(..) => Err("cannot serialize a closure".into()),
            _ => Err("cannot serialize a task handle".into()),
        }
    }
    pub(crate) fn decode(j: J) -> Result<Self, String> {
        match j {
            J::Bool(b) => Ok(Self::Bool(b)),
            J::String(s) => Ok(Self::Text(s.into())),
            J::Number(n) => {
                if let Some(i) = n.as_i64() {
                    Ok(Self::Int(i))
                } else if n.is_f64() {
                    Self::finite(n.as_f64().ok_or("invalid float")?)
                } else {
                    Err("integer out of range".into())
                }
            }
            d => Ok(Self::Data(d.into())),
        }
    }
}
/// VM arguments are consumed after a builtin call. Reuse unique containers,
/// with copy-on-write when a local, input or worker still holds an alias.
pub(crate) fn consume(name: &str, args: &mut [V]) -> Result<V, String> {
    use V::*;
    let take = |v: &mut V| std::mem::replace(v, Int(0));
    match (name, args) {
        ("put" | "std.map.put", [Data(obj), Text(key), value]) => {
            let map = std::sync::Arc::make_mut(obj)
                .as_object_mut()
                .ok_or("put expects a map")?;
            map.insert(key.to_string(), take(value).json()?);
            Ok(Data(obj.clone()))
        }
        ("append" | "std.array.append", [Data(arr), value]) => {
            let items = std::sync::Arc::make_mut(arr)
                .as_array_mut()
                .ok_or("append expects an array")?;
            items.push(take(value).json()?);
            Ok(Data(arr.clone()))
        }
        (_, args) => call(name, args),
    }
}

pub fn call(name: &str, args: &[V]) -> Result<V, String> {
    use V::*;
    let name = match (name, args) {
        ("std.text.len", [Text(_)]) => "len",
        ("std.array.len", [Data(v)]) if v.is_array() => "len",
        ("std.map.len", [Data(v)]) if v.is_object() => "len",
        ("std.array.get", [Data(v), Int(_)]) if v.is_array() => "get",
        ("std.map.get", [Data(v), Text(_)]) if v.is_object() => "get",
        ("std.map.empty", _) => "map",
        ("std.map.put", _) => "put",
        ("std.array.append", _) => "append",
        ("std.math.dot", _) => "dot",
        ("std.math.sigmoid", _) => "sigmoid",
        ("std.json.parse", _) => "json_parse",
        ("std.json.stringify", _) => "json_stringify",
        ("std.convert.string", _) => "str",
        _ => name,
    };
    if name.starts_with("std.ai.")
        || name.starts_with("std.tensor.")
        || name.starts_with("std.data.")
    {
        return scientific::call(name, args);
    }
    match (name, args) {
        ("std.text.utf8", [Text(s)]) => Ok(Data(J::Array(s.bytes().map(J::from).collect()).into())),
        ("std.text.trim", [Text(s)]) => Ok(Text(s.trim().into())),
        ("std.text.lower", [Text(s)]) => Ok(Text(s.to_lowercase().into())),
        ("std.text.upper", [Text(s)]) => Ok(Text(s.to_uppercase().into())),
        ("std.text.contains", [Text(s), Text(t)]) => Ok(Bool(s.contains(t.as_ref()))),
        ("std.text.starts_with", [Text(s), Text(t)]) => Ok(Bool(s.starts_with(t.as_ref()))),
        ("std.text.ends_with", [Text(s), Text(t)]) => Ok(Bool(s.ends_with(t.as_ref()))),
        ("std.text.replace", [Text(s), Text(from), Text(to)]) => {
            Ok(Text(s.replace(from.as_ref(), to.as_ref()).into()))
        }
        ("std.text.split", [Text(s), Text(sep)]) => {
            if sep.is_empty() {
                return Err("split requires a nonempty separator".into());
            }
            Ok(Data(
                J::Array(s.split(sep.as_ref()).map(J::from).collect()).into(),
            ))
        }
        ("std.text.join", [Data(a), Text(sep)]) => {
            let parts = a
                .as_array()
                .ok_or("join expects an array")?
                .iter()
                .map(|v| v.as_str().ok_or("join expects strings"))
                .collect::<Result<Vec<_>, _>>()?;
            Ok(Text(parts.join(sep.as_ref()).into()))
        }
        ("std.text.slice", [Text(s), Int(start), Int(end)]) => {
            if s.is_ascii() {
                return Ok(Text(s[bounds(*start, *end, s.len())?].into()));
            }
            let range = bounds(*start, *end, s.chars().count())?;
            Ok(Text(
                s.chars()
                    .skip(range.start)
                    .take(range.len())
                    .collect::<String>()
                    .into(),
            ))
        }
        ("std.array.slice", [Data(a), Int(start), Int(end)]) => {
            let a = a.as_array().ok_or("slice expects an array")?;
            Ok(Data(
                J::Array(a[bounds(*start, *end, a.len())?].to_vec()).into(),
            ))
        }
        ("std.array.reverse", [Data(a)]) => {
            let a = a.as_array().ok_or("reverse expects an array")?;
            Ok(Data(J::Array(a.iter().rev().cloned().collect()).into()))
        }
        ("std.array.sum", [Data(a)]) => {
            let mut total = Int(0);
            for j in a.as_array().ok_or("sum expects an array")? {
                if !j.is_number() {
                    return Err("sum expects numbers".into());
                }
                total = total.binary(&crate::compiler::Instruction::Add, V::decode(j.clone())?)?;
            }
            Ok(total)
        }
        ("std.map.has", [Data(m), Text(key)]) => Ok(Bool(
            m.as_object()
                .ok_or("has expects a map")?
                .contains_key(key.as_ref()),
        )),
        ("std.map.keys" | "std.map.values", [Data(m)]) => {
            let mut entries = m
                .as_object()
                .ok_or("expected a map")?
                .iter()
                .collect::<Vec<_>>();
            entries.sort_unstable_by_key(|(k, _)| *k);
            Ok(Data(
                J::Array(
                    entries
                        .into_iter()
                        .map(|(k, v)| {
                            if name == "std.map.keys" {
                                J::String(k.clone())
                            } else {
                                v.clone()
                            }
                        })
                        .collect(),
                )
                .into(),
            ))
        }
        ("std.json.is_null", [v]) => Ok(Bool(matches!(v,Data(j) if j.is_null()))),
        ("std.math.abs", [Int(i)]) => i
            .checked_abs()
            .map(Int)
            .ok_or_else(|| "integer overflow".into()),
        ("std.math.abs", [Float(x)]) => V::finite(x.abs()),
        ("std.math.sqrt", [x]) => {
            V::finite(x.number()?.sqrt()).map_err(|_| "sqrt requires a non-negative number".into())
        }
        ("std.math.floor" | "std.math.ceil" | "std.math.round", [Int(i)]) => Ok(Int(*i)),
        ("std.math.floor", [Float(x)]) => V::finite(x.floor()),
        ("std.math.ceil", [Float(x)]) => V::finite(x.ceil()),
        ("std.math.round", [Float(x)]) => V::finite(x.round()),
        ("std.math.min", [Int(x), Int(y)]) => Ok(Int(*x.min(y))),
        ("std.math.max", [Int(x), Int(y)]) => Ok(Int(*x.max(y))),
        ("std.math.min", [x, y]) => V::finite(x.number()?.min(y.number()?)),
        ("std.math.max", [x, y]) => V::finite(x.number()?.max(y.number()?)),
        ("std.math.pow", [x, y]) => V::finite(x.number()?.powf(y.number()?))
            .map_err(|_| "invalid or overflowing power".into()),
        ("std.convert.int", [Text(s)]) => s
            .trim()
            .parse()
            .map(Int)
            .map_err(|_| "invalid integer".into()),
        ("std.convert.int", [Int(i)]) => Ok(Int(*i)),
        ("std.convert.int", [Float(x)]) if *x >= i64::MIN as f64 && *x < -(i64::MIN as f64) => {
            Ok(Int(*x as i64))
        }
        ("std.convert.float", [Text(s)]) => {
            V::finite(s.trim().parse().map_err(|_| "invalid float")?)
        }
        ("std.convert.float", [x]) => V::finite(x.number()?),
        ("str", [v]) => Ok(Text(v.clone().render()?.into())),
        ("map", []) => Ok(Data(J::Object(Default::default()).into())),
        ("put", [Data(obj), Text(key), v]) => {
            let mut data = obj.clone();
            std::sync::Arc::make_mut(&mut data)
                .as_object_mut()
                .ok_or("put expects a map")?
                .insert(key.to_string(), v.clone().json()?);
            Ok(Data(data))
        }
        ("append", [Data(arr), v]) => {
            let mut data = arr.clone();
            std::sync::Arc::make_mut(&mut data)
                .as_array_mut()
                .ok_or("append expects an array")?
                .push(v.clone().json()?);
            Ok(Data(data))
        }
        ("get", [Data(d), key]) => {
            let val = match key {
                Text(k) => d.get(k.as_ref()),
                Int(i) => d.get(usize::try_from(*i).map_err(|_| "invalid index")?),
                _ => return Err("invalid key".into()),
            };
            V::decode(val.ok_or("missing key or index")?.clone())
        }
        ("len", [Text(s)]) => Ok(Int(s.chars().count() as i64)),
        ("len", [Data(d)]) => match d.as_ref() {
            J::Array(a) => Ok(Int(a.len() as i64)),
            J::Object(m) => Ok(Int(m.len() as i64)),
            _ => Err("invalid length".into()),
        },
        ("json_parse", [Text(s)]) => V::decode(serde_json::from_str(s).map_err(|e| e.to_string())?),
        ("json_stringify", [Data(data)]) => Ok(Text(data.to_string().into())),
        ("json_stringify", [v]) => Ok(Text(v.clone().json()?.to_string().into())),
        ("sigmoid", [n]) => V::finite(1.0 / (1.0 + (-n.number()?).exp())),
        ("std.math.multiply", [Data(a), Data(b)]) => vector::multiply(
            a.as_array().ok_or("expected vector")?,
            b.as_array().ok_or("expected vector")?,
        ),
        ("dot", [Data(a), Data(b)]) => {
            let a = a.as_array().ok_or("expected vector")?;
            let b = b.as_array().ok_or("expected vector")?;
            if a.len() != b.len() {
                return Err("vector length mismatch".into());
            }
            V::finite(vector::dot(a, b)?)
        }
        _ => Err(format!("invalid arguments to {name}")),
    }
}
fn bounds(start: i64, end: i64, len: usize) -> Result<std::ops::Range<usize>, String> {
    let start = usize::try_from(start).map_err(|_| "negative start")?;
    let end = usize::try_from(end).map_err(|_| "negative end")?;
    if start > end || end > len {
        return Err("invalid slice range".into());
    }
    Ok(start..end)
}

#[test]
fn consuming_put_moves_unique_array_storage_and_reuses_map() {
    use std::sync::Arc;
    let map = Arc::new(serde_json::json!({}));
    let original = Arc::as_ptr(&map);
    let array = serde_json::json!([1, 2, 3]);
    let buffer = array.as_array().unwrap().as_ptr();
    let mut args = [V::Data(map), V::Text("rows".into()), V::Data(array.into())];
    let V::Data(result) = consume("put", &mut args).unwrap() else {
        panic!("expected map")
    };
    assert_eq!(original, Arc::as_ptr(&result));
    assert_eq!(buffer, result["rows"].as_array().unwrap().as_ptr());
}

#[test]
fn consuming_append_preserves_live_aliases() {
    let shared = std::sync::Arc::new(serde_json::json!([1]));
    let mut args = [V::Data(shared.clone()), V::Int(2)];
    let result = consume("append", &mut args).unwrap().json().unwrap();
    assert_eq!(result, serde_json::json!([1, 2]));
    assert_eq!(*shared, serde_json::json!([1]));
}
