use super::{function, Symbols, Type, I};

pub(super) fn guard(ty: &Type, v: &str, parameter: bool) -> Result<String, String> {
    let check = match ty {
        Type::Any => return Ok(String::new()),
        Type::Int => "Int(_)",
        Type::Float => "Float(_)",
        Type::Bool => "Bool(_)",
        Type::String => "Text(_)",
        Type::Array => "Array(_)",
        Type::Map => "Map(_)",
        Type::Closure => "Closure(..)",
        Type::Task => "Task(_)",
        Type::Var(i) | Type::Numeric(i) | Type::Scalar(i) => {
            let restrict=match ty{
                Type::Numeric(_)=>"if !matches!(item,Int(_)|Float(_)){return Err(\"expected number\");}",
                Type::Scalar(_)=>"if !matches!(item,Int(_)|Float(_)|Bool(_)|Text(_)){return Err(\"expected scalar\");}",
                _=>""
            };
            return Ok(format!("{{let item={v};{restrict}let kind=std::mem::discriminant(item); if {parameter}{{bindings.entry({i}).or_insert(kind);}} if bindings.get(&{i})!=Some(&kind){{return Err(\"generic type mismatch\");}}}}\n"));
        }
        Type::List(t) => {
            let nested = guard(t, "elem", parameter)?;
            return Ok(format!("{{let Array(items)={v} else{{return Err(\"expected array\")}};for elem in items.iter(){{{nested}}}}}\n"));
        }
        Type::RecordType(r) => {
            let mut fields = String::new();
            for (name, t) in r.resolved_fields() {
                let nested = guard(&t, "field", parameter)?;
                fields += &format!(
                    "{{let field=fields.get({name:?}).ok_or(\"missing field\")?;{nested}}}"
                );
            }
            return Ok(format!(
                "{{let Map(fields)={v} else{{return Err(\"expected record\")}};{fields}}}\n"
            ));
        }
        _ => return Err(format!("unsupported type {ty}")),
    };
    Ok(format!(
        "if !matches!({v},{check}){{return Err(\"native type mismatch\");}}\n"
    ))
}

pub(super) fn builtin(name: &str, args: &[String]) -> Result<String, String> {
    let call = match (name, args.len()) {
        ("map" | "std.map.empty", 0) => return Ok("Map(Arc::default())".into()),
        ("put" | "std.map.put", 3) => "put",
        ("get", 2) => "get",
        ("append" | "std.array.append", 2) => "append",
        ("len", 1) => "len",
        _ if name.starts_with("std.math.")
            || matches!(name, "dot" | "sigmoid")
            || name.starts_with("std.array.")
            || name.starts_with("std.text.")
            || matches!(name, "std.map.get" | "std.map.len") =>
        {
            return Ok(format!("library({name:?},&[{}])?", args.join(",")))
        }
        _ => return Err(format!("unsupported native call {name}")),
    };
    Ok(format!("{call}({})?", args.join(",")))
}

pub(super) fn block(
    body: &[I],
    count: usize,
    arity: Option<usize>,
    symbols: &Symbols,
) -> Result<String, String> {
    let nested = function("nested", count + arity.unwrap_or(0), body, symbols)?;
    let mut setup = String::new();
    let mut args = String::new();
    for i in 0..count {
        let used = body.iter().any(|op| match op {
            I::Load(s)
            | I::Invoke(s, _)
            | I::Check {
                parameter: Some(s), ..
            } => *s == i,
            I::Closure(..) | I::Submit(_) => true,
            _ => false,
        });
        if used {
            setup += &format!("let cap{i}=capture(&l{i});");
            if arity.is_some() {
                args += &format!(",cap{i}.clone()");
            } else {
                args += &format!(",cap{i}");
            }
        } else {
            args += ",Int(0)";
        }
    }
    let make = if let Some(n) = arity {
        for i in 0..n {
            args += &format!(",args[{i}].clone()");
        }
        format!("Closure({n},Arc::new(move|out,d,args|nested(out,d{args})))")
    } else {
        format!("submit(move||nested(&mut Vec::new(),depth+1{args}))?")
    };
    Ok(format!("{{{nested}{setup}{make}}}"))
}
