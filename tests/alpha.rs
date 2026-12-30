use nexa_runtime::{compiler, package, Vm};
use std::{
    io::{BufRead, BufReader, Read, Write},
    path::Path,
    process::{Command, Stdio},
};
fn eval(src: &str) -> Result<Vec<String>, String> {
    let code = compiler::compile(&format!("fn main(){{{src}}}"))?;
    Ok(Vm::new(1).unwrap().run(&code)?.to_vec())
}
#[test]
fn collections() {
    assert_eq!(eval(r#"let a=[1,2];let b=append(a,3);let m=put(map(),"list",b);print(m.list[2]);print(len(a));print(len("☕猫"));print(len(m));"#).unwrap(),["3","2","2","1"]);
}
#[test]
fn numeric() {
    assert_eq!(
        eval("print(-1.5*2);print(5/2);print(5.0/2);print(dot([1,2],[3,4]));print(sigmoid(0));")
            .unwrap(),
        ["-3", "2", "2.5", "11", "0.5"]
    );
}
#[test]
fn json() {
    assert_eq!(
        eval(r#"let x=json_parse("[null,true,1.25]");print(json_stringify(x));print(x[1]);"#)
            .unwrap(),
        ["[null,true,1.25]", "true"]
    );
}
#[test]
fn errors() {
    for src in [
        "print([0][-1]);",
        "print(map().x);",
        "print(dot([1],[]));",
        "print(1.0/0);",
        "print(append(1,2));",
        "print(len());",
        "let t=worker.submit {1};print([t]);",
    ] {
        assert!(eval(src).is_err(), "{src}");
    }
}
#[test]
fn inference() {
    let source = package::bundle(Path::new("examples/classify.nx")).unwrap();
    let code = compiler::compile(&source).unwrap();
    let mut vm = Vm::new(2).unwrap();
    assert_eq!(
        vm.run_input(&code, r#"{"features":[2,4]}"#).unwrap(),
        [r#"{"positive":true,"score":0.5}"#]
    );
    assert!(vm.run_input(&code, r#"{"features":[0,4]}"#).unwrap()[0].contains("false"));
}
#[test]
fn worker_capture() {
    assert_eq!(
        eval("let a=[1];let t=worker.submit {a[0]};a=[2];print(worker.wait(t));").unwrap(),
        ["1"]
    );
}
#[test]
fn imports_and_output() {
    let dir = std::env::temp_dir().join(format!("nexa-test-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("cycle.nx");
    std::fs::write(&path, "import \"cycle.nx\";").unwrap();
    assert!(package::bundle(&path).unwrap_err().contains("cyclic"));
    let target = dir.join("out.nx");
    let bundle = || {
        Command::new(env!("CARGO_BIN_EXE_nexa"))
            .args(["bundle", "examples/classify.nx", "--output"])
            .arg(&target)
            .output()
            .unwrap()
    };
    assert!(bundle().status.success());
    assert!(!bundle().status.success());
    assert!(compiler::compile(&std::fs::read_to_string(&target).unwrap()).is_ok());
    std::fs::remove_file(target).unwrap();
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(dir).unwrap();
}
#[test]
fn http() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_nexa"))
        .args([
            "serve",
            "examples/classify.nx",
            "--workers",
            "1",
            "--port",
            "0",
        ])
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let response = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut line = String::new();
        BufReader::new(child.stderr.take().unwrap())
            .read_line(&mut line)
            .unwrap();
        let addr = line
            .trim()
            .strip_prefix("POST http://")
            .unwrap()
            .strip_suffix("/run")
            .unwrap();
        let mut stream = std::net::TcpStream::connect(addr).unwrap();
        stream
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        let data = r#"{"features":[2,4]}"#;
        write!(stream,"POST /run HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{data}",data.len()).unwrap();
        let mut buf = String::new();
        stream.read_to_string(&mut buf).unwrap();
        buf
    }));
    let _ = child.kill();
    child.wait().unwrap();
    let buf = response.unwrap();
    assert!(buf.starts_with("HTTP/1.1 200"), "{buf}");
    assert!(buf.contains("positive"));
}
