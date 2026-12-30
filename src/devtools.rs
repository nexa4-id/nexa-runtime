use nexa_runtime::{
    compiler::{self, Instruction as I},
    lexer::{lex, TokenKind},
    Vm,
};
use std::{
    collections::BTreeMap,
    io::{self, IsTerminal, Write},
    time::Instant,
};

pub fn doctor() -> Result<(), String> {
    println!(
        "Nexa {} on {}-{}",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    println!(
        "Executable {}",
        std::env::current_exe()
            .map_err(|e| e.to_string())?
            .display()
    );
    println!(
        "Logical CPUs {}",
        std::thread::available_parallelism().map_err(|e| e.to_string())?
    );
    let code = compiler::compile(
        "fn double(x){return x*2;}fn main(){let task=async {double(21)};print(await {task});}",
    )?;
    let mut vm = Vm::with_jit(1).map_err(|e| e.to_string())?;
    if vm.run(&code)? != ["42"] {
        return Err("unexpected smoke test output".into());
    }
    println!("Compiler, VM and worker OK");
    println!(
        "Native JIT {}",
        if vm.jit_stats().completed > 0 {
            "OK"
        } else {
            "unavailable, using portable VM"
        }
    );
    println!(
        "{} standard functions",
        nexa_runtime::standard_functions().len()
    );
    Ok(())
}

pub fn benchmark(code: &[I], data: &str, workers: usize, jit: bool) -> Result<(), String> {
    let mut vm = if jit {
        Vm::with_jit(workers)
    } else {
        Vm::new(workers)
    }
    .map_err(|e| e.to_string())?;
    let mut samples = Vec::new();
    let mut expected = None;
    for i in 0..12 {
        let before = vm.jit_stats().completed;
        let start = Instant::now();
        let lines = vm.run_input(code, data)?;
        let elapsed = start.elapsed();
        if expected.get_or_insert_with(|| lines.to_vec()) != lines {
            return Err("benchmark output changed".into());
        }
        if jit && before == vm.jit_stats().completed {
            return Err("no native execution in benchmark sample".into());
        }
        if i >= 3 {
            samples.push(elapsed);
        }
    }
    samples.sort_unstable();
    let ms = |i: usize| samples[i].as_secs_f64() * 1000.;
    println!(
        "{} workers={workers} warmups=3 samples=9 min={:.6} ms median={:.6} ms max={:.6} ms",
        if jit { "JIT" } else { "VM" },
        ms(0),
        ms(4),
        ms(8)
    );
    Ok(())
}
fn with_main(source: &str, strict: bool) -> Result<Vec<I>, String> {
    let build = if strict {
        compiler::compile_strict
    } else {
        compiler::compile
    };
    match build(source) {
        Err(e) if e == "missing fn main()" => build(&format!("{source}\nfn main(){{}}")),
        result => result,
    }
}
pub fn tests(source: String, strict: bool) -> Result<(), String> {
    let mut code = with_main(&source, strict)?;
    let names: Vec<_> = code
        .iter()
        .filter_map(|op| match op {
            I::DefineFunction(name, params, _) if name.starts_with("test_") => {
                Some((name.clone(), params.len()))
            }
            _ => None,
        })
        .collect();
    if names.is_empty() {
        return Err("no test_* functions found".into());
    }
    let mut failures = 0;
    for (name, arity) in &names {
        let result = (|| -> Result<(), String> {
            if *arity != 0 {
                return Err("tests require zero arguments".into());
            }
            let main = code
                .iter_mut()
                .find(|op| matches!(op,I::DefineFunction(n,_,_) if n=="main"))
                .ok_or("missing main")?;
            *main = I::DefineFunction(
                "main".into(),
                vec![],
                vec![
                    I::Call(name.clone(), 0),
                    I::JumpIfFalse(5),
                    I::Bool(true),
                    I::Print,
                    I::Halt,
                    I::Bool(false),
                    I::Print,
                    I::Halt,
                ],
            );
            let mut vm = Vm::new(1).map_err(|e| e.to_string())?;
            let lines = vm.run(&code)?;
            if lines.last().is_some_and(|line| line == "true") {
                Ok(())
            } else {
                Err("returned false or zero".into())
            }
        })();
        match result {
            Ok(()) => println!("ok {name}"),
            Err(e) => {
                failures += 1;
                println!("FAILED {name}: {e}");
            }
        }
    }
    println!("{} passed, {failures} failed", names.len() - failures);
    if failures == 0 {
        Ok(())
    } else {
        Err("test suite failed".into())
    }
}

#[derive(Default)]
struct Session {
    definitions: String,
    bindings: BTreeMap<String, String>,
}
impl Session {
    fn eval(&mut self, line: &str) -> Result<(), String> {
        let tokens = lex(line)?;
        if matches!(tokens[0].kind, TokenKind::Fn | TokenKind::Struct) || line.starts_with("enum ")
        {
            let defs = format!("{}\n{line}", self.definitions);
            compiler::compile(&format!("{defs}\nfn main(){{}}"))?;
            self.definitions = defs;
            return Ok(());
        }
        let mut source = format!("{}\nfn main(){{\n", self.definitions);
        for (key, v) in &self.bindings {
            source += &format!(
                "let {key}=json_parse({});\n",
                serde_json::to_string(v).unwrap()
            );
        }
        let line = line.trim_end_matches(';');
        let save = match (&tokens[0].kind, tokens.get(1).map(|t| &t.kind)) {
            (TokenKind::Let, Some(TokenKind::Ident(key))) => {
                source += &format!("{line};print(json_stringify({key}));");
                Some(key)
            }
            (TokenKind::Ident(key), Some(TokenKind::Equal)) => {
                source += &format!("{line};print(json_stringify({key}));");
                Some(key)
            }
            (TokenKind::Print, _) => {
                source += &format!("{line};");
                None
            }
            (TokenKind::Eof, _) => return Ok(()),
            _ => {
                source += &format!("print({line});");
                None
            }
        };
        source += "\n}";
        let mut vm = Vm::new(1).map_err(|e| e.to_string())?;
        let mut lines = vm.run(&compiler::compile(&source)?)?.to_vec();
        if let Some(key) = save {
            let json = lines.pop().ok_or("no binding result")?;
            serde_json::from_str::<serde_json::Value>(&json).map_err(|e| e.to_string())?;
            self.bindings.insert(key.clone(), json);
        }
        for line in lines {
            println!("{line}");
        }
        Ok(())
    }
}
pub fn repl() -> Result<(), String> {
    let stdin = io::stdin();
    let interactive = stdin.is_terminal();
    let mut session = Session::default();
    if interactive {
        println!("Nexa REPL. :help for commands.");
    }
    loop {
        if interactive {
            print!("nx> ");
            io::stdout().flush().map_err(|e| e.to_string())?;
        }
        let mut line = String::new();
        if stdin.read_line(&mut line).map_err(|e| e.to_string())? == 0 {
            break;
        }
        match line.trim(){
            ":quit"|":q"=>break,
            ":reset"=>session=Session::default(),
            ":help"=>println!("One line per expression, let, assignment or function. :reset clears state. :quit exits."),
            expr=>if let Err(e)=session.eval(expr){eprintln!("error: {e}");},
        }
    }
    Ok(())
}
