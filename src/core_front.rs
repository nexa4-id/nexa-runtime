//! The source frontend lives in compiler/frontend.nx. This host only assembles
//! its stack instructions and resolves symbolic branch labels.
use nexa_runtime::{
    compiler::{self, Instruction as I},
    Vm,
};
use std::collections::HashMap;
const SOURCE: &str = include_str!("../compiler/frontend.nx");
const SEED: &str = include_str!("../compiler/frontend.ir");

fn number(v: &str) -> Result<usize, String> {
    v.parse::<usize>()
        .ok()
        .filter(|n| *n <= 65535)
        .ok_or_else(|| format!("invalid operand {v}"))
}
fn pair(v: &str) -> Result<(&str, usize), String> {
    let (name, n) = v.split_once(' ').ok_or("missing arity")?;
    Ok((name, number(n)?))
}
fn assemble(ir: &str) -> Result<Vec<I>, String> {
    let mut code = Vec::new();
    let mut lines = ir.lines().peekable();
    while let Some(header) = lines.next() {
        let (name, arity) = pair(header.strip_prefix("fn ").ok_or("missing function")?)?;
        let mut labels = HashMap::new();
        let mut ops = Vec::new();
        while let Some(line) = lines.next_if(|s| !s.starts_with("fn ")) {
            if let Some(key) = line.strip_prefix("label ") {
                if labels.insert(key, ops.len()).is_some() {
                    return Err("duplicate label".into());
                }
            } else {
                ops.push(line);
            }
        }
        let mut body = Vec::new();
        for line in ops {
            let (op, arg) = line.split_once(' ').unwrap_or((line, ""));
            body.push(match op {
                "float" => I::Float(arg.parse().map_err(|_| "invalid float")?),
                "int" => I::Const(arg.parse().map_err(|_| "invalid integer")?),
                "text" => I::Text(serde_json::from_str(arg).map_err(|_| "invalid string")?),
                "true" | "false" => I::Bool(op == "true"),
                "load" => I::Load(number(arg)?),
                "store" => I::Store(number(arg)?),
                "array" => I::Array(number(arg)?),
                "jump" => I::Jump(*labels.get(arg).ok_or("unknown label")?),
                "whenfalse" => I::JumpIfFalse(*labels.get(arg).ok_or("unknown label")?),
                "call" => {
                    let (target, n) = pair(arg)?;
                    I::Call(target.into(), n)
                }
                "return" => I::Return,
                "print" => I::Print,
                "throw" => I::Call("@throw".into(), 1),
                "neg" => I::Neg,
                "+" => I::Add,
                "-" => I::Sub,
                "*" => I::Mul,
                "/" => I::Div,
                "<" => I::Lt,
                "<=" => I::Le,
                ">" => I::Gt,
                ">=" => I::Ge,
                "==" => I::Eq,
                "!=" => I::Ne,
                _ => return Err(format!("unknown instruction {op}")),
            });
        }
        code.push(I::DefineFunction(
            name.into(),
            vec![String::new(); arity],
            body,
        ));
    }
    Ok(code)
}
fn emit(code: &[I], source: &str) -> Result<String, String> {
    if source.len() > 65536 {
        return Err("Core source exceeds 64 KiB".into());
    }
    let input = serde_json::Value::String(source.replace("\r\n", "\n")).to_string();
    let mut vm = Vm::new(1).map_err(|e| e.to_string())?;
    Ok(vm.run_input(code, &input)?.join("\n") + "\n")
}
pub fn compile(source: &str) -> Result<Vec<I>, String> {
    assemble(&emit(&assemble(SEED)?, source)?)
}
pub fn run(args: Vec<String>) -> Result<(), String> {
    match args.as_slice() {
        [cmd] if cmd == "--bootstrap" => {
            let seed = emit(&compiler::compile(&SOURCE.replace("\r\n", "\n"))?, SOURCE)?;
            let one = emit(&assemble(&seed)?, SOURCE)?;
            let two = emit(&assemble(&one)?, SOURCE)?;
            if seed != one || one != two || two != SEED.replace("\r\n", "\n") {
                return Err("frontend bootstrap differs from checked-in IR".into());
            }
            println!(
                "Core bootstrap OK, seed and stages 1/2 identical ({} bytes)",
                two.len()
            );
        }
        [file] => {
            let source = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
            let code = compile(&source)?;
            let mut vm = Vm::new(1).map_err(|e| e.to_string())?;
            for line in vm.run(&code)? {
                println!("{line}");
            }
        }
        _ => return Err("usage: nexa core FILE | nexa core --bootstrap".into()),
    }
    Ok(())
}

pub fn direct(source: &str, target: Option<&str>, output: &str) -> Result<(), String> {
    use std::io::Write;
    let default = format!(
        "{}-{}",
        std::env::consts::OS,
        if cfg!(target_arch = "aarch64") {
            "arm64"
        } else {
            "x64"
        }
    );
    let target = target.unwrap_or(&default);
    if !matches!(
        target,
        "windows-x64" | "linux-x64" | "linux-arm64" | "macos-arm64"
    ) {
        return Err("select --target windows-x64, linux-x64, linux-arm64 or macos-arm64".into());
    }
    let ir = emit(&assemble(SEED)?, source)?;
    let input = serde_json::to_string(&format!(
        "{target}\r{}",
        ir.lines().collect::<Vec<_>>().join("\n")
    ))
    .map_err(|e| e.to_string())?;
    let machine = compiler::compile(include_str!("../compiler/machine.nx"))?;
    let mut vm = Vm::new(1).map_err(|e| e.to_string())?;
    let mut image = Vec::new();
    for chunk in vm.run_input(&machine, &input)? {
        image.extend(serde_json::from_str::<Vec<u8>>(chunk).map_err(|e| e.to_string())?);
    }
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o755);
    }
    options
        .open(output)
        .and_then(|mut out| out.write_all(&image))
        .map_err(|e| e.to_string())?;
    #[cfg(target_os = "macos")]
    if target == "macos-arm64"
        && !std::process::Command::new("codesign")
            .args(["-s", "-", "-i", "org.nexa.core", output])
            .status()
            .map_err(|e| e.to_string())?
            .success()
    {
        return Err("ad hoc signing failed".into());
    }
    Ok(())
}
