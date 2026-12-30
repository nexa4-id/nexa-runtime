//! Native scalar backend. Only compiler-owned names and escaped literals
//! reach rustc. Each basic block uses single-assignment temporaries.
mod lower;
use nexa_runtime::compiler::{Instruction as I, Type};
use std::{
    collections::{BTreeSet, HashMap},
    env, fs,
    path::Path,
    process::Command,
};

type Symbols<'a> = HashMap<&'a str, (usize, usize)>;

fn pop(stack: &mut Vec<String>) -> Result<String, String> {
    stack.pop().ok_or_else(|| "invalid operand stack".into())
}

// A single natural loop can use native branches instead of a block dispatcher.
// Keep the dispatcher for nested loops and jumps into the loop body.
struct LoopPlan {
    head: usize,
    back: usize,
    exits: BTreeSet<usize>,
}
impl LoopPlan {
    fn analyze(code: &[I]) -> Option<Self> {
        let mut edges = code.iter().enumerate().filter_map(|(pc, op)| match op {
            I::Jump(t) if *t <= pc => Some((*t, pc)),
            _ => None,
        });
        let (head, back) = edges.next()?;
        if edges.next().is_some() {
            return None;
        }
        let mut exits = BTreeSet::new();
        for (pc, op) in code.iter().enumerate() {
            if let I::Jump(t) | I::JumpIfFalse(t) = op {
                if pc == back {
                    continue;
                }
                if *t <= pc || (pc < head && *t > head && *t <= back) {
                    return None;
                }
                exits.insert(*t);
            }
        }
        (exits.len() < 64).then_some(Self { head, back, exits })
    }
    fn open(&self, start: usize, out: &mut String) {
        if start == 0 {
            for t in self
                .exits
                .iter()
                .rev()
                .filter(|&&t| t <= self.head || t > self.back)
            {
                *out += &format!("'b{t}:{{\n");
            }
        }
        if self.exits.contains(&start) {
            *out += "}\n";
        }
        if start == self.head {
            *out += "'repeat:loop{\n";
            for t in self
                .exits
                .iter()
                .rev()
                .filter(|&&t| t > self.head && t <= self.back)
            {
                *out += &format!("'b{t}:{{\n");
            }
        }
    }
}

fn function(id: &str, arity: usize, code: &[I], symbols: &Symbols) -> Result<String, String> {
    let mut starts = BTreeSet::from([0, code.len()]);
    let mut count = arity;
    for (pc, op) in code.iter().enumerate() {
        match op {
            I::Jump(t) | I::JumpIfFalse(t) => {
                if *t > code.len() {
                    return Err("invalid branch".into());
                }
                starts.extend([*t, pc + 1]);
            }
            I::Return | I::Halt => {
                starts.insert(pc + 1);
            }
            I::Store(i) | I::Reassign(i) | I::Load(i) => count = count.max(i + 1),
            _ => {}
        }
    }
    let mut out = format!("fn {id}(output:&mut Vec<String>,depth:usize");
    for i in 0..arity {
        out += &format!(",mut l{i}:Value");
    }
    out += ")->R<Value>{if depth>256{return Err(\"native call depth exceeded\");}\n";
    out+="let mut bindings=std::collections::BTreeMap::<usize,std::mem::Discriminant<Value>>::new();\n";
    for i in arity..count {
        out += &format!("let mut l{i}=Int(0);\n");
    }
    let plan = LoopPlan::analyze(code);
    if plan.is_none() {
        out += "let mut block=0usize;loop{match block{\n";
    }
    let starts: Vec<_> = starts.into_iter().collect();
    for pair in starts.windows(2) {
        let (start, end) = (pair[0], pair[1]);
        let mut stack = Vec::new();
        if let Some(p) = &plan {
            p.open(start, &mut out);
            out += "{\n";
        } else {
            out += &format!("{start}=>{{\n");
        }
        for (pc, op) in code.iter().enumerate().take(end).skip(start) {
            let expr = match op {
                I::Offset(_) => continue,
                I::Const(n) => format!("Int({n})"),
                I::Float(n) => format!("Float(f64::from_bits({}))", n.to_bits()),
                I::Bool(v) => format!("Bool({v})"),
                I::Load(i) => format!("l{i}.clone()"),
                I::Text(s) => format!("Text({s:?}.into())"),
                I::Array(n) => {
                    let start = stack.len().checked_sub(*n).ok_or("array stack underflow")?;
                    format!("array(vec![{}])?", stack.split_off(start).join(","))
                }
                I::Closure(n, arity, body) => lower::block(body, *n, Some(*arity), symbols)?,
                I::Submit(body) => lower::block(body, count, None, symbols)?,
                I::Wait => format!("wait({})?", pop(&mut stack)?),
                I::Invoke(i, n) => {
                    let start = stack
                        .len()
                        .checked_sub(*n)
                        .ok_or("invalid closure arguments")?;
                    format!(
                        "invoke(&l{i},output,depth+1,vec![{}])?",
                        stack.split_off(start).join(",")
                    )
                }
                I::Store(i) | I::Reassign(i) => {
                    out += &format!("l{i}={};\n", pop(&mut stack)?);
                    continue;
                }
                I::Check {
                    expected,
                    parameter,
                    ..
                } => {
                    let v = match parameter {
                        Some(i) if *i < arity => format!("l{i}"),
                        Some(_) => return Err("invalid parameter".into()),
                        None => stack.last().ok_or("missing checked value")?.clone(),
                    };
                    out += &lower::guard(expected, &format!("&{v}"), parameter.is_some())?;
                    continue;
                }
                I::Neg => format!("Sub(Int(0),{})?", pop(&mut stack)?),
                I::Add
                | I::Sub
                | I::Mul
                | I::Div
                | I::Eq
                | I::Ne
                | I::Lt
                | I::Le
                | I::Gt
                | I::Ge => {
                    let b = pop(&mut stack)?;
                    let a = pop(&mut stack)?;
                    format!("{op:?}({a},{b})?")
                }
                I::Call(name, n) => {
                    if !symbols.contains_key(name.as_str()) {
                        let start = stack.len().checked_sub(*n).ok_or("invalid call")?;
                        lower::builtin(name, &stack.split_off(start))?
                    } else {
                        let (callee, expected) = symbols
                            .get(name.as_str())
                            .ok_or_else(|| format!("unsupported call {name}"))?;
                        if n != expected || *n > stack.len() {
                            return Err("invalid call".into());
                        }
                        let mut call = format!("f{callee}(output,depth+1");
                        for arg in stack.drain(stack.len() - n..) {
                            call += &format!(",{arg}");
                        }
                        call + ")?"
                    }
                }
                I::Print => {
                    out += &format!("output.push({}.render()?);\n", pop(&mut stack)?);
                    continue;
                }
                I::Pop => {
                    pop(&mut stack)?;
                    continue;
                }
                I::Jump(t) => {
                    if let Some(p) = &plan {
                        if pc == p.back {
                            out += "continue 'repeat;\n";
                        } else {
                            out += &format!("break 'b{t};\n");
                        }
                    } else {
                        out += &format!("block={t};\n");
                    }
                    continue;
                }
                I::JumpIfFalse(t) => {
                    if plan.is_some() {
                        out += &format!("if !{}.condition()?{{break 'b{t};}}\n", pop(&mut stack)?);
                        continue;
                    }
                    out += &format!(
                        "block=if {}.condition()?{{{end}}}else{{{t}}};\n",
                        pop(&mut stack)?
                    );
                    continue;
                }
                I::Return | I::Halt => {
                    out += &format!("return Ok({});\n", pop(&mut stack)?);
                    continue;
                }
                _ => {
                    return Err(format!(
                        "unsupported instruction at {pc}, use build without --native"
                    ))
                }
            };
            out += &format!("let t{pc}={expr};\n");
            stack.push(format!("t{pc}"));
        }
        if !stack.is_empty() {
            return Err("nonempty stack at block boundary".into());
        }
        if plan.is_none()
            && !matches!(
                code[end - 1],
                I::Return | I::Halt | I::Jump(_) | I::JumpIfFalse(_)
            )
        {
            out += &format!("block={end};\n");
        }
        out += "}\n";
        if plan.as_ref().is_some_and(|p| p.back + 1 == end) {
            out += "}\n";
        }
    }
    if let Some(p) = plan {
        if p.exits.contains(&code.len()) {
            out += "}\n";
        }
        return Ok(out + "Err(\"invalid control flow\")}\n");
    }
    Ok(out + "_=>return Err(\"invalid control flow\"),}}}\n")
}

// Every value entering a call or local must be an integer. A comparison
// can use 0/1 only when its sole consumer is the next conditional jump.
fn integer_only(code: &[I], symbols: &Symbols) -> bool {
    code.iter().all(|def| {
        let I::DefineFunction(_, _, body) = def else {
            return true;
        };
        body.iter().enumerate().all(|(pc, op)| match op {
            I::Eq | I::Ne | I::Ge | I::Gt | I::Le | I::Lt => {
                matches!(body.get(pc + 1), Some(I::JumpIfFalse(_)))
            }
            I::Call(name, _) => symbols.contains_key(name.as_str()),
            I::Const(_)
            | I::Offset(_)
            | I::Neg
            | I::Load(_)
            | I::Store(_)
            | I::Reassign(_)
            | I::Add
            | I::Sub
            | I::Mul
            | I::Div
            | I::Print
            | I::Pop
            | I::Jump(_)
            | I::JumpIfFalse(_)
            | I::Return
            | I::Check {
                expected: Type::Int | Type::Any,
                ..
            } => true,
            _ => false,
        })
    })
}

fn emit(code: &[I]) -> Result<String, String> {
    let mut symbols = Symbols::new();
    for (id, op) in code.iter().enumerate() {
        if let I::DefineFunction(name, params, _) = op {
            symbols.insert(name, (id, params.len()));
        }
    }
    let &(entry, 0) = symbols.get("main").ok_or("missing main")? else {
        return Err("main must take no parameters".into());
    };
    let mut source = String::from(if integer_only(code, &symbols) {
        include_str!("aot/integer.rs")
    } else {
        concat!(
            include_str!("aot/runtime.rs"),
            "\n",
            include_str!("aot/heap.rs")
        )
    });
    source.push('\n');
    for (id, op) in code.iter().enumerate() {
        if let I::DefineFunction(name, params, body) = op {
            source += &function(&format!("f{id}"), params.len(), body, &symbols)
                .map_err(|e| format!("native function {name}: {e}"))?;
        }
    }
    source+=&format!("fn main(){{let mut output=Vec::new();if let Err(e)=f{entry}(&mut output,0){{eprintln!(\"error: {{e}}\");std::process::exit(1);}}for line in output{{println!(\"{{line}}\");}}}}");
    Ok(source)
}

pub fn build(
    code: &[I],
    input: &Path,
    output: Option<&str>,
    target: Option<&str>,
) -> Result<(), String> {
    if let Some(t) = target {
        if t.is_empty()
            || !t
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
            || t.starts_with('-')
        {
            return Err("expected a Rust target triple".into());
        }
    }
    let windows = target.map_or(cfg!(windows), |t| t.contains("windows"));
    let path = output.map_or_else(
        || input.with_extension(if windows { "exe" } else { "" }),
        |s| Path::new(s).to_owned(),
    );
    if path.exists() {
        return Err(format!("{} already exists", path.display()));
    }
    let source = emit(code)?;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let temp = tempfile::tempdir_in(parent).map_err(|e| e.to_string())?;
    let src = temp.path().join("program.rs");
    let exe = temp
        .path()
        .join(if windows { "program.exe" } else { "program" });
    fs::write(&src, source).map_err(|e| e.to_string())?;
    let mut cmd = Command::new(env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()));
    cmd.args([
        "--edition=2021",
        "-O",
        "-C",
        "debuginfo=0",
        "-C",
        "panic=abort",
    ]);
    if let Some(t) = target {
        cmd.arg("--target").arg(t);
    }
    let status = cmd
        .arg(src)
        .arg("-o")
        .arg(&exe)
        .status()
        .map_err(|e| format!("native build needs rustc and a linker: {e}"))?;
    if !status.success() {
        return Err(format!("rustc failed ({status})"));
    }
    fs::hard_link(exe, &path).map_err(|e| format!("{}: {e}", path.display()))?;
    println!("Built native {}", path.display());
    Ok(())
}
