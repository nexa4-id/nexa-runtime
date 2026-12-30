use crate::compiler::Instruction;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub(crate) enum Value {
    Int(i64),
    Float(f64),
    Data(Arc<serde_json::Value>),
    Bool(bool),
    Text(Arc<str>),
    Closure(usize, Arc<Vec<Instruction>>, Arc<[Value]>),
    Task(usize),
    UnavailableTask,
}

impl Value {
    fn kind(&self) -> &'static str {
        match self {
            Self::Closure(..) => "closure",
            Self::Float(_) => "float",
            Self::Data(_) => "JSON",
            Self::Int(_) => "integer",
            Self::Bool(_) => "boolean",
            Self::Text(_) => "string",
            Self::Task(_) | Self::UnavailableTask => "task",
        }
    }

    pub fn condition(self) -> Result<bool, String> {
        match self {
            Self::Int(n) => Ok(n != 0),
            Self::Bool(b) => Ok(b),
            other => Err(format!(
                "condition requires integer or boolean, got {}",
                other.kind()
            )),
        }
    }

    pub fn render(self) -> Result<String, String> {
        match self {
            Self::Data(v) => Ok(v.to_string()),
            Self::Float(v) => Ok(v.to_string()),
            Self::Int(n) => Ok(n.to_string()),
            Self::Bool(b) => Ok(b.to_string()),
            Self::Text(s) => Ok(s.to_string()),
            Self::Closure(..) => Err("cannot print a closure".into()),
            _ => Err("cannot print a task handle".into()),
        }
    }

    pub fn binary(self, op: &Instruction, rhs: Self) -> Result<Self, String> {
        use Instruction::*;
        use Value::{Bool as Boolean, Int, Text as StringValue};
        if matches!(self, Self::Float(_)) || matches!(rhs, Self::Float(_)) {
            let a = self.number()?;
            let b = rhs.number()?;
            return match op {
                Add => Self::finite(a + b),
                Sub => Self::finite(a - b),
                Mul => Self::finite(a * b),
                Div => Self::finite(a / b),
                Eq => Ok(Boolean(a == b)),
                Ne => Ok(Boolean(a != b)),
                Lt => Ok(Boolean(a < b)),
                Le => Ok(Boolean(a <= b)),
                Gt => Ok(Boolean(a > b)),
                Ge => Ok(Boolean(a >= b)),
                _ => Err("invalid float operation".into()),
            };
        }
        let result = match (&self, op, &rhs) {
            (Int(a), Add, Int(b)) => a.checked_add(*b),
            (Int(a), Sub, Int(b)) => a.checked_sub(*b),
            (Int(a), Mul, Int(b)) => a.checked_mul(*b),
            (Int(a), Div, Int(b)) => a.checked_div(*b),
            (Int(a), Lt, Int(b)) => return Ok(Boolean(a < b)),
            (Int(a), Le, Int(b)) => return Ok(Boolean(a <= b)),
            (Int(a), Gt, Int(b)) => return Ok(Boolean(a > b)),
            (Int(a), Ge, Int(b)) => return Ok(Boolean(a >= b)),
            (StringValue(a), Add, StringValue(b)) => {
                return Ok(StringValue(format!("{a}{b}").into()))
            }
            (Int(a), Eq | Ne, Int(b)) => return Ok(Boolean((a == b) == matches!(op, Eq))),
            (Boolean(a), Eq | Ne, Boolean(b)) => return Ok(Boolean((a == b) == matches!(op, Eq))),
            (StringValue(a), Eq | Ne, StringValue(b)) => {
                return Ok(Boolean((a == b) == matches!(op, Eq)))
            }
            _ => {
                return Err(format!(
                    "invalid operands for {op:?}: {} and {}",
                    self.kind(),
                    rhs.kind()
                ))
            }
        };
        result
            .map(Int)
            .ok_or_else(|| "arithmetic overflow or division by zero".into())
    }
}
