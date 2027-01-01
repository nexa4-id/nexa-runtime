use nexa_runtime::{compiler, package, Vm};
use std::{
    env, fs,
    io::{self, Write},
    path::Path,
    process::{Child, Command},
    thread,
    time::Duration,
};

fn pause(line: usize, values: &[(String, String)]) -> Result<(), String> {
    eprintln!("Paused before line {line} (locals, p NAME, continue, quit)");
    loop {
        eprint!("debug> ");
        io::stderr().flush().map_err(|e| e.to_string())?;
        let mut command = String::new();
        if io::stdin()
            .read_line(&mut command)
            .map_err(|e| e.to_string())?
            == 0
        {
            return Ok(());
        }
        match command.split_whitespace().collect::<Vec<_>>().as_slice() {
            ["locals"] => {
                for (name, value) in values {
                    eprintln!("{name} = {value}");
                }
            }
            ["p", name] => match values.iter().rev().find(|(n, _)| n == name) {
                Some((n, v)) => eprintln!("{n} = {v}"),
                None => eprintln!("No local named {name}"),
            },
            ["c" | "continue"] => return Ok(()),
            ["q" | "quit"] => return Err("debug session stopped".into()),
            _ => eprintln!("locals | p NAME | continue | quit"),
        }
    }
}

pub fn debug(args: Vec<String>) -> Result<(), String> {
    let [path, flag, selection] = args.as_slice() else {
        return Err("debug FILE --break 3,7".into());
    };
    if flag != "--break" {
        return Err("expected --break".into());
    }
    let source = fs::read_to_string(path).map_err(|e| e.to_string())?;
    if source
        .lines()
        .any(|line| line.trim_start().starts_with("import "))
    {
        return Err("debug a standalone file or use nexa bundle first".into());
    }
    let count = source.lines().count();
    let lines = selection
        .split(',')
        .map(|s| {
            s.parse::<usize>()
                .ok()
                .filter(|n| (1..=count).contains(n))
                .ok_or_else(|| format!("invalid breakpoint {s}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let code = compiler::compile_debug(&source, &lines)?;
    let mut vm = Vm::new(2).map_err(|e| e.to_string())?;
    for line in vm.run_with_breaks(&code, "null", Some(pause))? {
        println!("{line}");
    }
    Ok(())
}

fn stop(child: &mut Option<Child>) -> io::Result<()> {
    if let Some(mut process) = child.take() {
        if process.try_wait()?.is_none() {
            if let Err(error) = process.kill() {
                if process.try_wait()?.is_none() {
                    return Err(error);
                }
            }
            process.wait()?;
        }
    }
    Ok(())
}

// The bundled source includes imported files. Compare content, not timestamp granularity.
fn snapshot(path: &str, input: Option<&str>) -> Result<(String, String), String> {
    let source = package::bundle(Path::new(path))?;
    let data = input
        .map(fs::read_to_string)
        .transpose()
        .map_err(|e| e.to_string())?
        .unwrap_or_default();
    Ok((source, data))
}

pub fn watch(args: Vec<String>) -> Result<(), String> {
    let mut args = args.into_iter().peekable();
    let file = if args.peek().is_some_and(|s| !s.starts_with('-')) {
        args.next().unwrap()
    } else {
        "main.nx".into()
    };
    let mut options = Vec::new();
    let mut input = None;
    let mut mode = "run";
    while let Some(flag) = args.next() {
        let value = args
            .next()
            .ok_or_else(|| format!("missing value for {flag}"))?;
        match flag.as_str() {
            "--workers" => {}
            "--input" => input = Some(value.clone()),
            "--port" => mode = "serve",
            _ => return Err(format!("unknown dev option {flag}")),
        }
        options.extend([flag, value]);
    }
    if mode == "serve" && input.is_some() {
        return Err("--port and --input cannot be combined".into());
    }
    let exe = env::current_exe().map_err(|e| e.to_string())?;
    let mut last = None;
    let mut child = None;
    eprintln!("Watching {file}. Ctrl+C to stop.");
    loop {
        let next = snapshot(&file, input.as_deref());
        if last.as_ref() != Some(&next) {
            thread::sleep(Duration::from_millis(120));
            if snapshot(&file, input.as_deref()) != next {
                continue;
            }
            stop(&mut child).map_err(|e| e.to_string())?;
            match &next {
                Ok(_) => {
                    eprintln!("Reloading {file}");
                    child = Some(
                        Command::new(&exe)
                            .arg(mode)
                            .arg(&file)
                            .args(&options)
                            .spawn()
                            .map_err(|e| e.to_string())?,
                    );
                }
                Err(e) => eprintln!("Waiting for valid sources: {e}"),
            }
            last = Some(next);
        }
        if let Some(process) = &mut child {
            if process.try_wait().map_err(|e| e.to_string())?.is_some() {
                child = None;
            }
        }
        thread::sleep(Duration::from_millis(300));
    }
}
