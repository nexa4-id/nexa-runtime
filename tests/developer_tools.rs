use serde_json::{json, Value};
use std::{
    fs,
    io::Write,
    process::{Command, Output, Stdio},
};
fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_nexa"))
}
fn pipe(args: &[&str], input: &[u8]) -> Output {
    let mut child = cli()
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn independent_app() {
    let dir = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    let app = elsewhere
        .path()
        .join(format!("demo{}", std::env::consts::EXE_SUFFIX));
    fs::write(
        dir.path().join("main.nx"),
        "import \"math.nx\";\nfn main(){print(twice(input()));}",
    )
    .unwrap();
    fs::write(
        dir.path().join("math.nx"),
        "fn twice(x:int)->int{return x*2;}",
    )
    .unwrap();
    let build = || {
        cli()
            .current_dir(dir.path())
            .args(["build", "--strict", "--output"])
            .arg(&app)
            .output()
            .unwrap()
    };
    let out = build();
    assert!(out.status.success(), "{out:?}");
    assert!(!build().status.success());
    drop(dir);
    fs::write(elsewhere.path().join("input.json"), "21").unwrap();
    let result = Command::new(&app)
        .current_dir(elsewhere.path())
        .env("PATH", "")
        .args(["--input", "input.json"])
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    assert_eq!(String::from_utf8(result.stdout).unwrap().trim(), "42");
}
#[test]
fn doctor_bench_and_tests() {
    for args in [
        &["doctor"][..],
        &[
            "bench",
            "examples/service.nx",
            "--input",
            "missing-fixture.json",
        ][..],
        &["bench", "examples/native.nx", "--workers", "1"][..],
        &["test", "examples/unit.nx", "--strict"][..],
    ] {
        let out = cli().args(args).output().unwrap();
        if args.contains(&"missing-fixture.json") {
            assert!(!out.status.success());
            continue;
        }
        assert!(out.status.success(), "{out:?}");
        let text = String::from_utf8(out.stdout).unwrap();
        assert!(
            text.contains(match args[0] {
                "doctor" => "worker OK",
                "bench" => "median=",
                _ => "2 passed, 0 failed",
            }),
            "{text}"
        );
    }
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("main.nx"),"fn test_a(){return false;} fn test_b(){return 1/0;} fn test_c(){return true;} fn main(){print(99);}").unwrap();
    let out = cli().current_dir(dir.path()).arg("test").output().unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8(out.stdout)
        .unwrap()
        .contains("1 passed, 2 failed"));
}
#[test]
fn formatter_preserves_tokens_and_comments() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("main.nx");
    fs::write(&file, "fn main(){\n// { foo\nprint(\"} //\");  \n}").unwrap();
    let run = |check| {
        let mut cmd = cli();
        cmd.arg("fmt").arg(&file);
        if check {
            cmd.arg("--check");
        }
        cmd.output().unwrap().status.success()
    };
    assert!(!run(true));
    assert!(run(false));
    assert!(run(true));
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        "fn main(){\n    // { foo\n    print(\"} //\");\n}\n"
    );
    fs::write(&file, "fn main(){").unwrap();
    assert!(!run(false));
    assert_eq!(fs::read_to_string(file).unwrap(), "fn main(){");
}
#[test]
fn repl_retains_state_and_recovers() {
    let out = pipe(
        &["repl"],
        b"let x=5\nfn twice(x){return x*2;}\nx=twice(x)\n1/0\nx+2\n:reset\n42\n:q\n",
    );
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8(out.stdout)
            .unwrap()
            .lines()
            .collect::<Vec<_>>(),
        ["12", "42"]
    );
    assert!(String::from_utf8_lossy(&out.stderr).contains("division by zero"));
}
#[test]
fn lsp_roundtrip() {
    let mut frames = String::new();
    let doc = json!({"uri":"file:///test.nx","text":"fn main(){print(unknown);}"});
    for msg in [
        json!({"id":1,"method":"initialize"}),
        json!({"method":"textDocument/didOpen","params":{"textDocument":doc}}),
        json!({"method":"textDocument/didChange","params":{"textDocument":doc,"contentChanges":[{"text":"fn main(){\nprint(\"🌱\");\n}"}]}}),
        json!({"id":2,"method":"textDocument/formatting","params":{"textDocument":doc}}),
        json!({"id":3,"method":"textDocument/completion"}),
        json!({"id":4,"method":"shutdown"}),
        json!({"method":"exit"}),
    ] {
        let s = msg.to_string();
        frames += &format!("Content-Length: {}\r\n\r\n{}", s.len(), s);
    }
    let out = pipe(&["lsp"], frames.as_bytes());
    assert!(out.status.success(), "{out:?}");
    let mut data = std::str::from_utf8(&out.stdout).unwrap();
    let mut messages = Vec::<Value>::new();
    while !data.is_empty() {
        let (h, b) = data.split_once("\r\n\r\n").unwrap();
        let len = h
            .strip_prefix("Content-Length: ")
            .unwrap()
            .parse::<usize>()
            .unwrap();
        messages.push(serde_json::from_str(&b[..len]).unwrap());
        data = &b[len..];
    }
    assert_eq!(messages.len(), 6);
    assert!(messages[1]["params"]["diagnostics"][0]["message"]
        .as_str()
        .unwrap()
        .contains("unknown variable"));
    assert_eq!(messages[2]["params"]["diagnostics"], json!([]));
    assert!(messages[3]["result"][0]["newText"]
        .as_str()
        .unwrap()
        .contains("    print"));
    assert!(messages[4]["result"]
        .as_array()
        .unwrap()
        .iter()
        .any(|c| c["label"] == "std.ai.grad"));
}
