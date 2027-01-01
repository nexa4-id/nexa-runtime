use std::collections::BTreeMap;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc, Mutex,
};
type Callable = dyn Fn(&mut Vec<String>, usize, &[Value]) -> R<Value> + Send + Sync;

enum Job {
    Running(std::thread::JoinHandle<R<Value>>),
    Ready(R<Value>),
}
static ACTIVE: AtomicUsize = AtomicUsize::new(0);
struct Permit;
impl Drop for Permit {
    fn drop(&mut self) {
        ACTIVE.fetch_sub(1, Ordering::Release);
    }
}
fn reserve(max: usize) -> bool {
    let mut n = ACTIVE.load(Ordering::Acquire);
    while n < max {
        match ACTIVE.compare_exchange_weak(n, n + 1, Ordering::AcqRel, Ordering::Acquire) {
            Ok(_) => return true,
            Err(next) => n = next,
        }
    }
    false
}
fn submit(work: impl FnOnce() -> R<Value> + Send + 'static) -> R<Value> {
    static LIMIT: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    let max = *LIMIT.get_or_init(|| {
        std::thread::available_parallelism()
            .map_or(1, usize::from)
            .min(64)
    });
    let run = move || match work()? {
        Task(_) | Unavailable => Err("cannot transfer task handles between workers"),
        other => Ok(other),
    };
    let job = if reserve(max) {
        let permit = Permit;
        Job::Running(
            std::thread::Builder::new()
                .spawn(move || {
                    let _guard = permit;
                    run()
                })
                .map_err(|_| "cannot start worker")?,
        )
    } else {
        Job::Ready(run())
    };
    Ok(Task(Arc::new(Mutex::new(Some(job)))))
}
fn wait(v: Value) -> R<Value> {
    let Task(task) = v else {
        return Err("invalid task handle");
    };
    let job = task
        .lock()
        .map_err(|_| "worker failure")?
        .take()
        .ok_or("invalid or reused task handle")?;
    match job {
        Job::Ready(r) => r,
        Job::Running(t) => t.join().map_err(|_| "worker panic")?,
    }
}
fn capture(v: &Value) -> Value {
    match v {
        Task(_) => Unavailable,
        _ => v.clone(),
    }
}
fn invoke(v: &Value, out: &mut Vec<String>, depth: usize, args: &[Value]) -> R<Value> {
    match v {
        Closure(n, f) if *n == args.len() => f(out, depth, args),
        _ => Err("invalid closure call"),
    }
}
fn quote(s: &str) -> String {
    use std::fmt::Write;
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\x08' => out.push_str("\\b"),
            '\x0c' => out.push_str("\\f"),
            '\0'..='\x1f' => write!(out, "\\u{:04x}", c as u32).unwrap(),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}
impl Value {
    fn data(&self) -> R<()> {
        match self {
            Closure(..) | Task(_) | Unavailable => Err("expected data value"),
            _ => Ok(()),
        }
    }
    fn json(&self) -> R<String> {
        match self {
            Text(s) => Ok(quote(s)),
            Float(x) => Ok(format!("{x:?}")),
            Array(a) => Ok(format!(
                "[{}]",
                a.iter().map(Value::json).collect::<R<Vec<_>>>()?.join(",")
            )),
            Map(m) => Ok(format!(
                "{{{}}}",
                m.iter()
                    .map(|(k, v)| Ok(format!("{}:{}", quote(k), v.json()?)))
                    .collect::<R<Vec<_>>>()?
                    .join(",")
            )),
            Int(v) => Ok(v.to_string()),
            Bool(v) => Ok(v.to_string()),
            _ => Err("cannot print a task or closure"),
        }
    }
    fn render(&self) -> R<String> {
        match self {
            Text(s) => Ok(s.to_string()),
            Float(v) => Ok(v.to_string()),
            _ => self.json(),
        }
    }
}
fn array(a: Vec<Value>) -> R<Value> {
    for v in &a {
        v.data()?;
    }
    Ok(Array(Arc::new(a)))
}
fn put(mut obj: Value, key: Value, v: Value) -> R<Value> {
    let (Map(m), Text(k)) = (&mut obj, key) else {
        return Err("expected map and key");
    };
    v.data()?;
    Arc::make_mut(m).insert(k, v);
    Ok(obj)
}
fn get(obj: Value, key: Value) -> R<Value> {
    match (obj, key) {
        (Array(a), Int(i)) => a
            .get(usize::try_from(i).map_err(|_| "invalid index")?)
            .cloned(),
        (Map(m), Text(k)) => m.get(&k).cloned(),
        _ => None,
    }
    .ok_or("missing key or index")
}
fn len(obj: Value) -> R<Value> {
    Ok(Int(match obj {
        Array(a) => a.len(),
        Map(m) => m.len(),
        Text(s) => s.chars().count(),
        _ => return Err("expected array, map or text"),
    } as i64))
}

fn bounds(lo: i64, hi: i64, n: usize) -> R<std::ops::Range<usize>> {
    let a = usize::try_from(lo).map_err(|_| "negative start")?;
    let b = usize::try_from(hi).map_err(|_| "negative end")?;
    if a > b || b > n {
        return Err("invalid slice range");
    }
    Ok(a..b)
}
fn append(mut a: Value, v: Value) -> R<Value> {
    let Array(items) = &mut a else {
        return Err("expected array");
    };
    v.data()?;
    Arc::make_mut(items).push(v);
    Ok(a)
}
fn finite(x: f64) -> R<Value> {
    if x.is_finite() {
        Ok(Float(x))
    } else {
        Err("non-finite float")
    }
}
fn library(name: &str, args: &[Value]) -> R<Value> {
    match (name, args) {
        ("std.math.abs", [Int(i)]) => i.checked_abs().map(Int).ok_or(OVERFLOW),
        ("std.math.abs", [Float(x)]) => finite(x.abs()),
        ("std.math.sqrt", [x]) => finite(x.clone().number()?.sqrt()),
        ("std.math.floor" | "std.math.ceil" | "std.math.round", [Int(x)]) => Ok(Int(*x)),
        ("std.math.floor", [Float(x)]) => finite(x.floor()),
        ("std.math.ceil", [Float(x)]) => finite(x.ceil()),
        ("std.math.round", [Float(x)]) => finite(x.round()),
        ("std.math.min", [Int(x), Int(y)]) => Ok(Int(*x.min(y))),
        ("std.math.max", [Int(x), Int(y)]) => Ok(Int(*x.max(y))),
        ("std.math.min", [a, b]) => finite(a.clone().number()?.min(b.clone().number()?)),
        ("std.math.max", [a, b]) => finite(a.clone().number()?.max(b.clone().number()?)),
        ("std.math.pow", [a, b]) => finite(a.clone().number()?.powf(b.clone().number()?)),
        ("std.math.sigmoid" | "sigmoid", [x]) => finite(1.0 / (1.0 + (-x.clone().number()?).exp())),
        ("dot" | "std.math.dot" | "std.math.multiply", [Array(a), Array(b)]) => {
            if a.len() != b.len() {
                return Err("vector length mismatch");
            }
            let mut products = a
                .iter()
                .zip(b.iter())
                .map(|(x, y)| Ok(x.clone().number()? * y.clone().number()?));
            if name == "std.math.multiply" {
                array(
                    products
                        .map(|p: R<f64>| finite(p?))
                        .collect::<R<Vec<_>>>()?,
                )
            } else {
                finite(products.try_fold(0.0, |sum, x| Ok(sum + x?))?)
            }
        }
        ("std.text.len", [Text(t)]) => Ok(Int(t.chars().count() as i64)),
        ("std.array.len", [Array(a)]) => Ok(Int(a.len() as i64)),
        ("std.map.len", [Map(m)]) => Ok(Int(m.len() as i64)),
        ("std.array.get", [Array(_), Int(_)]) | ("std.map.get", [Map(_), Text(_)]) => {
            get(args[0].clone(), args[1].clone())
        }
        ("std.text.trim", [Text(t)]) => Ok(Text(t.trim().into())),
        ("std.text.lower", [Text(t)]) => Ok(Text(t.to_lowercase().into())),
        ("std.text.upper", [Text(t)]) => Ok(Text(t.to_uppercase().into())),
        ("std.text.contains", [Text(t), Text(x)]) => Ok(Bool(t.contains(x.as_ref()))),
        ("std.text.starts_with", [Text(t), Text(x)]) => Ok(Bool(t.starts_with(x.as_ref()))),
        ("std.text.ends_with", [Text(t), Text(x)]) => Ok(Bool(t.ends_with(x.as_ref()))),
        ("std.text.replace", [Text(t), Text(x), Text(y)]) => {
            Ok(Text(t.replace(x.as_ref(), y.as_ref()).into()))
        }
        ("std.text.split", [Text(t), Text(sep)]) if !sep.is_empty() => {
            array(t.split(sep.as_ref()).map(|s| Text(s.into())).collect())
        }
        ("std.text.join", [Array(a), Text(sep)]) => {
            let parts = a
                .iter()
                .map(|v| {
                    if let Text(s) = v {
                        Ok(s.as_ref())
                    } else {
                        Err("join expects strings")
                    }
                })
                .collect::<R<Vec<_>>>()?;
            Ok(Text(parts.join(sep.as_ref()).into()))
        }
        ("std.text.utf8", [Text(t)]) => array(t.bytes().map(|b| Int(i64::from(b))).collect()),
        ("std.text.slice", [Text(t), Int(lo), Int(hi)]) => {
            let range = bounds(*lo, *hi, t.chars().count())?;
            Ok(Text(
                t.chars()
                    .skip(range.start)
                    .take(range.len())
                    .collect::<String>()
                    .into(),
            ))
        }
        ("std.array.slice", [Array(a), Int(lo), Int(hi)]) => {
            array(a[bounds(*lo, *hi, a.len())?].to_vec())
        }
        ("std.array.reverse", [Array(a)]) => array(a.iter().rev().cloned().collect()),
        ("std.array.sum", [Array(a)]) => a
            .iter()
            .try_fold(Int(0), |total, v| add_numbers(total, v.clone())),
        _ => Err("invalid native library arguments"),
    }
}
