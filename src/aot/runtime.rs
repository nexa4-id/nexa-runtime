// Minimal scalar support linked into the generated application.
#![allow(unused, non_snake_case)]
#[derive(Clone)]
enum Value {
    Int(i64),
    Float(f64),
    Bool(bool),
    Text(Arc<str>),
    Array(Arc<Vec<Value>>),
    Map(Arc<BTreeMap<Arc<str>, Value>>),
    Closure(usize, Arc<Callable>),
    Task(Arc<Mutex<Option<Job>>>),
    Unavailable,
}
use Value::*;
type R<T> = Result<T, &'static str>;
const OVERFLOW: &str = "arithmetic overflow or division by zero";

impl Value {
    fn number(self) -> R<f64> {
        match self {
            Int(v) => Ok(v as f64),
            Float(v) => Ok(v),
            _ => Err("expected number"),
        }
    }
    fn condition(self) -> R<bool> {
        match self {
            Bool(v) => Ok(v),
            Int(v) => Ok(v != 0),
            _ => Err("condition requires integer or boolean"),
        }
    }
}

macro_rules! arithmetic {
    ($name:ident, $checked:ident, $op:tt) => {
        #[inline(always)]
        fn $name(a: Value, b: Value) -> R<Value> {
            if let (Int(x), Int(y)) = (&a, &b) {
                return x.$checked(*y).map(Int).ok_or(OVERFLOW);
            }
            let v = a.number()? $op b.number()?;
            if v.is_finite() { Ok(Float(v)) } else { Err("non-finite float") }
        }
    };
}
arithmetic!(add_numbers, checked_add, +);
fn Add(a: Value, b: Value) -> R<Value> {
    if let (Text(x), Text(y)) = (&a, &b) {
        return Ok(Text(format!("{x}{y}").into()));
    }
    add_numbers(a, b)
}
arithmetic!(Sub, checked_sub, -);
arithmetic!(Mul, checked_mul, *);
arithmetic!(Div, checked_div, /);
macro_rules! compare {
    ($name:ident, $op:tt, $bool:literal) => {
        #[inline(always)]
        fn $name(a: Value, b: Value) -> R<Value> {
            Ok(Bool(match (&a,&b) {
                (Int(x),Int(y)) => x $op y,
                (Bool(x),Bool(y)) if $bool => x $op y,
                (Text(x),Text(y)) if $bool => x $op y,
                _ => a.number()? $op b.number()?,
            }))
        }
    };
}
compare!(Eq, ==, true);
compare!(Ne, !=, true);
compare!(Ge, >=, false);
compare!(Gt, >, false);
compare!(Le, <=, false);
compare!(Lt, <, false);
