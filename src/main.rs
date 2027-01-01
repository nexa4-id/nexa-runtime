use nexa_runtime::{compiler, package, Vm};
use std::{env, fs, io::Write, path::Path, process::ExitCode};
mod aot;
mod app;
mod core_front;
mod develop;
mod devtools;
mod formatter;
mod jit;
mod lsp;
mod native_io;
mod server;
mod standalone;
mod wasm;

fn report(result: Result<(), String>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
fn main() -> ExitCode {
    match app::embedded() {
        Ok(Some((source, jit))) => return report(app::execute(&source, jit)),
        Err(e) => return report(Err(e.to_string())),
        Ok(None) => {}
    }
    let mut args = env::args().skip(1);
    let command = args.next().unwrap_or_else(|| "help".into());
    if matches!(command.as_str(), "help" | "--help" | "--version") {
        println!("Nexa {}", env!("CARGO_PKG_VERSION"));
        println!(
            "nexa run [FILE] [--workers N] [--input JSON_FILE] [--output NEW_FILE] [--memory | --check-leaks]
nexa debug FILE --break 3,7
nexa dev [FILE] [--workers N] [--input JSON_FILE | --port PORT]
nexa check [FILE] [--strict]
nexa build [FILE] [--output NEW_EXECUTABLE] [--strict] [--native [--target TRIPLE] | --jit | --wasm | --object | --direct [--target TRIPLE] | --standalone [--target windows-x64|linux-x64|macos-x64]]
nexa gpu opencl|cuda (read JSON from stdin)
nexa db-pool postgres|mysql SIZE (JSON array per stdin line)
nexa db-native postgres|mysql (read JSON from stdin)
nexa db FILE SQL [JSON_ARRAY]
nexa db-batch FILE SQL JSON_ROWS
nexa db-check sqlite|postgres|mysql
nexa sql postgres|mysql SQL [JSON_ARRAY]
nexa http URL [JSON_BODY]
nexa core FILE | nexa core --bootstrap
nexa bootstrap COMPILER.nx INPUT.nx --output FILE.wasm
nexa fmt [FILE] [--check]
nexa test [FILE] [--strict]
nexa bench [FILE] [--workers N] [--input JSON_FILE] [--jit]
nexa repl | doctor | lsp
nexa jit FILE [--workers N] [--input JSON_FILE] [--stats] [--bench] [--simd | --no-simd] [--cache-dir DIR] (Windows x64, Linux x64/ARM64)
nexa bundle FILE --output NEW_FILE
nexa serve FILE [--workers N] [--port PORT] [--instances N] [--queue N] [--queue-timeout-ms N] [--queue-mib N] [--connections N]
nexa std
nexa new DIRECTORY [--template NAME] | nexa new --list
nexa learn [NAME] | nexa learn start DIRECTORY | nexa learn lesson NUMBER
nexa learn check NUMBER | nexa learn progress
nexa init [--lib] [DIRECTORY]
nexa registry DIRECTORY [PORT]
nexa publish [--dry-run | --catalog INDEX_JSON]
nexa doc
nexa install NAME[@RANGE]
nexa add NAME@VERSION MODULE.nx
nexa install [--locked]
nexa install MODULE.nx NAME@VERSION
nexa tree | list | verify | update | remove NAME"
        );
        return ExitCode::SUCCESS;
    }
    match command.as_str() {
        "debug" => return report(develop::debug(args.collect())),
        "dev" => return report(develop::watch(args.collect())),
        "core" => return report(core_front::run(args.collect())),
        "bootstrap" => return report(wasm::bootstrap(args.collect())),
        "http" => {
            return report((|| {
                let url = args.next().ok_or("expected URL")?;
                let data = args.next();
                if args.next().is_some() {
                    return Err("too many HTTP arguments".into());
                }
                let value = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .map_err(|e| e.to_string())?
                    .block_on(nexa_runtime::network::request(&url, data.as_deref()))?;
                println!("{value}");
                Ok(())
            })())
        }
        "db-check" => {
            return report((|| {
                let engine = args.next().ok_or("expected engine")?;
                if args.next().is_some() {
                    return Err("expected one engine".into());
                }
                let params = [serde_json::json!("hello")];
                let sql = "SELECT CAST(? AS CHAR(5)), NULL";
                let response = match engine.as_str() {
                    "sqlite" => nexa_runtime::database::execute(":memory:", sql, &params)?,
                    #[cfg(any(windows, feature = "odbc"))]
                    "postgres" | "mysql" => nexa_runtime::odbc::query(&engine, sql, &params)?,
                    #[cfg(not(any(windows, feature = "odbc")))]
                    "postgres" | "mysql" => {
                        return Err("rebuild with --features odbc and unixODBC".into())
                    }
                    _ => return Err("expected sqlite, postgres or mysql".into()),
                };
                if response["rows"] != serde_json::json!([["hello", null]]) {
                    return Err("database round trip failed".into());
                }
                println!("{}", serde_json::json!({"engine":engine,"ok":true}));
                Ok(())
            })())
        }
        "db-native" | "db-pool" | "gpu" => return report(native_io::run(&command, args.collect())),
        "db-batch" | "sql" | "db" => {
            return report((|| {
                let path = args.next().ok_or("expected database path")?;
                let sql = args.next().ok_or("expected SQL statement")?;
                if command == "db-batch" {
                    let rows: Vec<Vec<serde_json::Value>> =
                        serde_json::from_str(&args.next().ok_or("expected JSON rows")?)
                            .map_err(|e| e.to_string())?;
                    if args.next().is_some() {
                        return Err("too many arguments".into());
                    }
                    println!("{}", nexa_runtime::database::batch(&path, &sql, &rows)?);
                    return Ok(());
                }
                let params: Vec<serde_json::Value> =
                    serde_json::from_str(&args.next().unwrap_or_else(|| "[]".into()))
                        .map_err(|e| e.to_string())?;
                if args.next().is_some() {
                    return Err("too many database arguments".into());
                }
                if command == "sql" {
                    #[cfg(any(windows, feature = "odbc"))]
                    println!("{}", nexa_runtime::odbc::query(&path, &sql, &params)?);
                    #[cfg(not(any(windows, feature = "odbc")))]
                    return Err("rebuild with --features odbc and unixODBC".into());
                } else {
                    println!("{}", nexa_runtime::database::execute(&path, &sql, &params)?);
                }
                Ok(())
            })())
        }
        "fmt" => return report(formatter::command(args.collect())),
        "repl" | "doctor" | "lsp" if args.len() != 0 => {
            return report(Err(format!("{command} does not accept arguments")))
        }
        "doctor" => return report(devtools::doctor()),
        "repl" => return report(devtools::repl()),
        "lsp" => return report(lsp::serve()),
        _ => {}
    }
    if command == "std" {
        for (name, n) in nexa_runtime::standard_functions() {
            println!("{name} ({n})");
        }
        return ExitCode::SUCCESS;
    }
    if matches!(
        command.as_str(),
        "init"
            | "new"
            | "learn"
            | "add"
            | "install"
            | "remove"
            | "tree"
            | "list"
            | "verify"
            | "update"
            | "registry"
            | "publish"
            | "doc"
    ) {
        return match package::command(&command, &args.collect::<Vec<_>>()) {
            Ok(msg) => {
                println!("{msg}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::FAILURE
            }
        };
    }
    let mut args = args.peekable();
    let path = if matches!(
        command.as_str(),
        "run" | "check" | "build" | "bench" | "test"
    ) && args.peek().is_none_or(|s| s.starts_with("--"))
    {
        "main.nx".to_owned()
    } else if let Some(path) = args.next() {
        path
    } else {
        eprintln!("expected a program file");
        return ExitCode::from(2);
    };
    let mut memory = false;
    let mut wasm = false;
    let mut jit_app = false;
    let mut native = false;
    let mut object = false;
    let mut standalone = false;
    let mut direct = false;
    let mut target = None;
    let mut bench_jit = false;
    let mut strict = false;
    let mut simd = true;
    let mut check_leaks = false;
    let mut bench = false;
    let mut cache = None;
    let mut stats = false;
    let mut n = std::thread::available_parallelism()
        .map_or(2, usize::from)
        .min(64);
    let mut input = None;
    let mut output = None;
    let mut instances = 1;
    let mut limits = server::Limits::default();
    let mut port = 8080u16;
    while let Some(flag) = args.next() {
        if command == "run" && matches!(flag.as_str(), "--memory" | "--check-leaks") {
            check_leaks |= flag == "--check-leaks";
            memory = true;
            continue;
        }
        if command == "build" && flag == "--wasm" {
            wasm = true;
            continue;
        }
        if command == "build" && flag == "--jit" {
            jit_app = true;
            continue;
        }
        if command == "build" && flag == "--direct" {
            direct = true;
            continue;
        }
        if command == "build" && flag == "--standalone" {
            standalone = true;
            continue;
        }
        if command == "build" && flag == "--object" {
            object = true;
            continue;
        }
        if command == "build" && flag == "--native" {
            native = true;
            continue;
        }
        if command == "bench" && flag == "--jit" {
            bench_jit = true;
            continue;
        }
        if matches!(command.as_str(), "check" | "test" | "build") && flag == "--strict" {
            strict = true;
            continue;
        }
        if command == "jit" && matches!(flag.as_str(), "--simd" | "--no-simd") {
            simd = flag == "--simd";
            continue;
        }
        if command == "jit" && flag == "--stats" {
            stats = true;
            continue;
        }
        if command == "jit" && flag == "--bench" {
            bench = true;
            continue;
        }
        let Some(value) = args.next() else {
            eprintln!("missing value for {flag}");
            return ExitCode::from(2);
        };
        match (flag.as_str(), command.as_str()) {
            ("--workers", "run" | "serve" | "jit" | "bench") => match value.parse() {
                Ok(v @ 1..=256) => n = v,
                _ => {
                    eprintln!("invalid worker count");
                    return ExitCode::from(2);
                }
            },
            ("--target", "build") => target = Some(value),
            ("--cache-dir", "jit") => cache = Some(std::path::PathBuf::from(value)),
            ("--input", "run" | "jit" | "bench") => input = Some(value),
            ("--output", "run" | "bundle" | "build") => output = Some(value),
            ("--queue", "serve") => match value.parse() {
                Ok(v @ 0..=65536) => limits.queue = v,
                _ => return report(Err("queue must be 0..65536".into())),
            },
            ("--queue-timeout-ms", "serve") => match value.parse() {
                Ok(v @ 1..=60000) => limits.wait_ms = v,
                _ => return report(Err("queue timeout must be 1..60000 ms".into())),
            },
            ("--queue-mib", "serve") => match value.parse() {
                Ok(v @ 1..=256) => limits.mib = v,
                _ => return report(Err("queue budget must be 1..256 MiB".into())),
            },
            ("--connections", "serve") => match value.parse() {
                Ok(v @ 1..=65536) => limits.connections = v,
                _ => return report(Err("connections must be 1..65536".into())),
            },
            ("--instances", "serve") => match value.parse() {
                Ok(v @ 1..=32) => instances = v,
                _ => {
                    eprintln!("invalid instance count");
                    return ExitCode::from(2);
                }
            },
            ("--port", "serve") => match value.parse() {
                Ok(v) => port = v,
                _ => {
                    eprintln!("invalid port");
                    return ExitCode::from(2);
                }
            },
            _ => {
                eprintln!("invalid option: {flag}");
                return ExitCode::from(2);
            }
        }
    }
    let run = || -> Result<(), String> {
        if direct {
            if object || native || wasm || jit_app || strict || standalone {
                return Err("use --direct as a separate Core build".into());
            }
            let source = fs::read_to_string(&path).map_err(|e| e.to_string())?;
            return core_front::direct(
                &source,
                target.as_deref(),
                output.as_deref().ok_or("expected --output")?,
            );
        }
        if standalone {
            if object || native || wasm || jit_app || strict {
                return Err("use --standalone as a separate Core build".into());
            }
            let source = fs::read_to_string(&path).map_err(|e| e.to_string())?;
            return standalone::build(
                &core_front::compile(&source)?,
                target.as_deref(),
                output.as_deref().ok_or("expected --output")?,
            );
        }
        if object && (wasm || jit_app || native) {
            return Err("--object requires a separate build".into());
        }
        if wasm && (jit_app || native) {
            return Err("--wasm requires a separate build".into());
        }
        if jit_app && native {
            return Err("choose either --jit or --native".into());
        }
        if target.is_some() && !native {
            return Err("--target requires --native".into());
        }
        let src = package::bundle(Path::new(&path))?;
        if command == "test" {
            return devtools::tests(src, strict);
        }
        let code = if strict {
            compiler::compile_strict(&src)?
        } else {
            compiler::compile(&src)?
        };
        let result = match command.as_str() {
            "check" => {
                println!("OK");
                return Ok(());
            }
            "build" if object => {
                #[cfg(all(nexa_native, target_arch = "x86_64"))]
                {
                    let path = output.ok_or("--object requires --output FILE.obj")?;
                    let bytes = nexa_runtime::vm::coff(&code)?;
                    fs::File::create_new(path)
                        .and_then(|mut f| f.write_all(&bytes))
                        .map_err(|e| e.to_string())?;
                    return Ok(());
                }
                #[cfg(not(all(nexa_native, target_arch = "x86_64")))]
                return Err("--object requires a Windows or Linux x64 host".into());
            }
            "build" if wasm => return wasm::build(&code, Path::new(&path), output.as_deref()),
            "build" if native => {
                return aot::build(
                    &code,
                    Path::new(&path),
                    output.as_deref(),
                    target.as_deref(),
                )
            }
            "build" => return app::build(&src, Path::new(&path), output.as_deref(), jit_app),
            "bundle" => {
                if output.is_none() {
                    return Err("bundle requires --output".into());
                }
                src
            }
            "serve" => return server::serve(code, n, port, instances, limits),
            "jit" | "run" | "bench" => {
                let data = match input {
                    Some(p) => fs::read_to_string(p).map_err(|e| e.to_string())?,
                    None => "null".into(),
                };
                serde_json::from_str::<serde_json::Value>(&data).map_err(|e| e.to_string())?;
                if command == "bench" {
                    return devtools::benchmark(&code, &data, n, bench_jit);
                }
                if command == "jit" {
                    let lines = jit::execute(&code, &data, n, bench, stats, cache, simd)?;
                    for line in lines {
                        println!("{line}");
                    }
                    return Ok(());
                }
                let mut vm = Vm::new(n).map_err(|e| e.to_string())?;
                if memory {
                    vm.enable_profile();
                }
                let mut result = String::new();
                for line in vm.run_input(&code, &data)? {
                    result.push_str(line);
                    result.push('\n');
                }
                if let Some(p) = vm.take_profile() {
                    drop(vm);
                    eprintln!(
                        "heap observed={} peak_live={} early_releases={} survivors={} task_sweeps={} reclaimed_tasks={}",
                        p.observed,
                        p.peak_live,
                        p.early_releases,
                        p.survivors(),p.task_sweeps,p.reclaimed_tasks
                    );
                    eprintln!(
                        "heap_sweeps={} released_roots={} heap_minor={} heap_major={} promoted_roots={}",
                        p.heap_sweeps, p.released_roots,p.heap_minor,p.heap_major,p.promoted_roots
                    );
                    let [text, data, closures] = p.live_by_kind();
                    eprintln!("tasks minor={} major={} promoted={} peak_pending={} live_text={text} live_data={data} live_closures={closures}",p.minor_collections,p.major_collections,p.promoted_tasks,p.peak_pending);
                    if check_leaks && p.survivors() != 0 {
                        return Err(format!(
                            "{} tracked allocations still live after VM teardown",
                            p.survivors()
                        ));
                    }
                }
                result
            }
            _ => return Err(format!("unknown command: {command}")),
        };
        if let Some(p) = output {
            fs::File::create_new(p)
                .and_then(|mut f| f.write_all(result.as_bytes()))
                .map_err(|e| e.to_string())?;
        } else {
            print!("{result}");
        }
        Ok(())
    };
    report(run())
}
