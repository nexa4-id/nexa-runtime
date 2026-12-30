//! Independent WebAssembly 1.0 writer for the integer subset.
use nexa_runtime::compiler::{Instruction as I, Type};
use std::{
    collections::{BTreeSet, HashMap},
    io::Write,
    path::Path,
};

fn u(out: &mut Vec<u8>, mut n: usize) {
    loop {
        let part = (n & 127) as u8;
        n >>= 7;
        out.push(if n == 0 { part } else { part | 128 });
        if n == 0 {
            break;
        }
    }
}
fn signed(out: &mut Vec<u8>, mut n: i64) {
    loop {
        let byte = (n & 127) as u8;
        n >>= 7;
        if (n == 0 && byte & 64 == 0) || (n == -1 && byte & 64 != 0) {
            out.push(byte);
            return;
        }
        out.push(byte | 128);
    }
}
fn section(out: &mut Vec<u8>, id: u8, data: Vec<u8>) {
    out.push(id);
    u(out, data.len());
    out.extend(data);
}
fn local(out: &mut Vec<u8>, op: u8, i: usize) {
    out.push(op);
    u(out, i)
}
fn set_pc(out: &mut Vec<u8>, pc: usize, target: usize) {
    out.push(0x41);
    signed(out, target as i64);
    local(out, 0x21, pc)
}
// Save operands, compute the result, then trap on signed overflow.
fn checked(out: &mut Vec<u8>, op: &I, a: usize) {
    let (b, r) = (a + 1, a + 2);
    local(out, 0x21, b);
    if matches!(op, I::Neg) {
        out.extend([0x42, 0]);
    }
    local(out, 0x21, a);
    let get = |o: &mut Vec<u8>, x| local(o, 0x20, x);
    get(out, a);
    get(out, b);
    out.push(match op {
        I::Add => 0x7c,
        I::Mul => 0x7e,
        _ => 0x7d,
    });
    local(out, 0x21, r);
    if matches!(op, I::Mul) {
        get(out, a);
        out.extend([0x50, 0x45, 0x04, 0x40]);
        get(out, r);
        get(out, a);
        out.push(0x7f);
        get(out, b);
        out.push(0x52);
    } else {
        get(out, a);
        get(out, r);
        out.push(0x85);
        get(out, b);
        get(out, if matches!(op, I::Add) { r } else { a });
        out.extend([0x85, 0x83, 0x42, 0, 0x53]);
    }
    out.extend([0x04, 0x40, 0x00, 0x0b]);
    if matches!(op, I::Mul) {
        out.push(0x0b);
    }
    get(out, r);
}

fn body(code: &[I], params: usize, ids: &HashMap<&str, usize>) -> Result<Vec<u8>, String> {
    let mut starts = BTreeSet::from([0, code.len()]);
    let mut slots = params;
    for (pc, op) in code.iter().enumerate() {
        match op {
            I::Load(i) | I::Store(i) | I::Reassign(i) => slots = slots.max(i + 1),
            I::Jump(t) | I::JumpIfFalse(t) => {
                starts.extend([*t, pc + 1]);
            }
            I::Return => {
                starts.insert(pc + 1);
            }
            _ => {}
        }
    }
    let pc = slots + 3;
    let mut out = vec![2];
    u(&mut out, slots + 3 - params);
    out.extend([0x7e, 1, 0x7f, 0x03, 0x40]); // i64 slots, i32 pc, loop
    let starts: Vec<_> = starts.into_iter().collect();
    for pair in starts.windows(2) {
        let (start, end) = (pair[0], pair[1]);
        local(&mut out, 0x20, pc);
        out.push(0x41);
        signed(&mut out, start as i64);
        out.extend([0x46, 0x04, 0x40]);
        for (pos, op) in code.iter().enumerate().take(end).skip(start) {
            match op{
                I::Offset(_)|I::Check{expected:Type::Int|Type::Any,..}=>{},
                I::Const(n)=>{out.push(0x42);signed(&mut out,*n);}
                I::Load(i)=>local(&mut out,0x20,*i),
                I::Store(i)|I::Reassign(i)=>local(&mut out,0x21,*i),
                I::Add|I::Sub|I::Mul|I::Neg=>checked(&mut out,op,slots),
                I::Div=>out.push(0x7f),
                I::Eq|I::Ne|I::Lt|I::Gt|I::Le|I::Ge if matches!(code.get(pos+1),Some(I::JumpIfFalse(_)))=>{
                    out.push(match op{I::Eq=>0x51,I::Ne=>0x52,I::Lt=>0x53,I::Gt=>0x55,I::Le=>0x57,_=>0x59});
                    out.push(0xad);
                }
                I::Call(name,_)=>{out.push(0x10);u(&mut out,*ids.get(name.as_str()).ok_or_else(||format!("unsupported Wasm call {name}"))?);}
                I::Print=>out.extend([0x10,0]),
                I::Pop=>out.push(0x1a),
                I::Jump(t)=>set_pc(&mut out,pc,*t),
                I::JumpIfFalse(t)=>{
                    out.extend([0x50,0x04,0x40]);set_pc(&mut out,pc,*t);
                    out.push(0x05);set_pc(&mut out,pc,end);out.push(0x0b);
                }
                I::Return=>out.push(0x0f),
                _=>return Err(format!("Wasm supports integer functions and branch comparisons only (instruction {pos})"))
            }
        }
        if !matches!(code[end - 1], I::Jump(_) | I::JumpIfFalse(_) | I::Return) {
            set_pc(&mut out, pc, end);
        }
        out.extend([0x0c, 1, 0x0b]);
    }
    out.extend([0x00, 0x0b, 0x00, 0x0b]);
    Ok(out)
}
pub fn build(code: &[I], input: &Path, output: Option<&str>) -> Result<(), String> {
    let mut ids = HashMap::new();
    let mut types = Vec::new();
    u(&mut types, code.len() + 1);
    types.extend([0x60, 1, 0x7e, 0]);
    let mut functions = Vec::new();
    u(&mut functions, code.len());
    for (i, def) in code.iter().enumerate() {
        let I::DefineFunction(name, params, _) = def else {
            return Err("expected function".into());
        };
        ids.insert(name.as_str(), i + 1);
        types.push(0x60);
        u(&mut types, params.len());
        types.extend(std::iter::repeat_n(0x7e, params.len()));
        types.extend([1, 0x7e]);
        u(&mut functions, i + 1);
    }
    let mut out = b"\0asm\x01\0\0\0".to_vec();
    section(&mut out, 1, types);
    section(&mut out, 2, b"\x01\x03env\x05print\0\0".to_vec());
    section(&mut out, 3, functions);
    let mut export = b"\x01\x04main\0".to_vec();
    u(&mut export, ids["main"]);
    section(&mut out, 7, export);
    let mut bodies = Vec::new();
    u(&mut bodies, code.len());
    for def in code {
        if let I::DefineFunction(name, params, ops) = def {
            let bytes = body(ops, params.len(), &ids).map_err(|e| format!("{name}: {e}"))?;
            u(&mut bodies, bytes.len());
            bodies.extend(bytes);
        }
    }
    section(&mut out, 10, bodies);
    let path = output.map_or_else(|| input.with_extension("wasm"), Into::into);
    publish(&path, &out)
}
fn publish(path: &Path, out: &[u8]) -> Result<(), String> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut tmp = tempfile::NamedTempFile::new_in(parent).map_err(|e| e.to_string())?;
    tmp.write_all(out).map_err(|e| e.to_string())?;
    tmp.persist_noclobber(path).map_err(|e| e.to_string())?;
    println!("Built {} ({} bytes)", path.display(), out.len());
    Ok(())
}

pub fn bootstrap(args: Vec<String>) -> Result<(), String> {
    use nexa_runtime::{compiler, package, Vm};
    let [compiler_path, input, flag, output] = args.as_slice() else {
        return Err("bootstrap COMPILER.nx INPUT.nx --output FILE.wasm".into());
    };
    if flag != "--output" {
        return Err("expected --output".into());
    }
    let source = std::fs::read_to_string(input).map_err(|e| e.to_string())?;
    let code = compiler::compile(&package::bundle(Path::new(compiler_path))?)?;
    let mut vm = Vm::new(1).map_err(|e| e.to_string())?;
    let [line] = vm.run_input(&code, &serde_json::Value::String(source).to_string())? else {
        return Err("compiler must print a single byte array".into());
    };
    let bytes: Vec<u8> = serde_json::from_str(line).map_err(|e| e.to_string())?;
    if !bytes.starts_with(b"\0asm\x01\0\0\0") {
        return Err("missing Wasm header".into());
    }
    publish(Path::new(output), &bytes)
}
