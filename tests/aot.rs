use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

fn build(input: &Path, output: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_nexa"))
        .arg("build")
        .arg(input)
        .arg("--output")
        .arg(output)
        .args(args)
        .output()
        .unwrap()
}
#[test]
fn native_matches_vm() {
    let dir = tempfile::tempdir().unwrap();
    let exe = dir
        .path()
        .join(format!("native demo{}", std::env::consts::EXE_SUFFIX));
    let host = Command::new("rustc").arg("-vV").output().unwrap();
    let version = String::from_utf8(host.stdout).unwrap();
    let triple = version
        .lines()
        .find_map(|s| s.strip_prefix("host: "))
        .unwrap();
    let input = Path::new("examples/aot.nx");
    let result = build(input, &exe, &["--native", "--target", triple, "--strict"]);
    assert!(result.status.success(), "{result:?}");
    let vm = Command::new(env!("CARGO_BIN_EXE_nexa"))
        .arg("run")
        .arg(input)
        .output()
        .unwrap();
    assert!(vm.status.success(), "{vm:?}");
    assert!(!build(input, &exe, &["--native"]).status.success());
    let app = Command::new(&exe)
        .current_dir(dir.path())
        .env("PATH", "")
        .output()
        .unwrap();
    assert!(app.status.success(), "{app:?}");
    assert_eq!(app.stdout, vm.stdout);
    assert_eq!(
        String::from_utf8(app.stdout).unwrap().replace('\r', ""),
        "25\n55\n12.5\ntrue\n"
    );
}
#[test]
fn fail_closed() {
    let dir = tempfile::tempdir().unwrap();
    let exe = dir.path().join("out.exe");
    for args in [
        &["--native"][..],
        &["--target", "bogus"],
        &["--native", "--target", "../custom.json"],
    ] {
        assert!(!build(Path::new("examples/patterns.nx"), &exe, args)
            .status
            .success());
        assert!(!exe.exists());
    }
}
#[test]
fn checked_native_error() {
    let dir = tempfile::tempdir().unwrap();
    let exe = dir.path().join("app.exe");
    let src = dir.path().join("src.nx");
    fs::write(
        &src,
        "fn f(x){return 10 / x;} fn main(){print(123);print(f(0));}",
    )
    .unwrap();
    let result = build(&src, &exe, &["--native"]);
    assert!(result.status.success(), "{result:?}");
    let app = Command::new(&exe).output().unwrap();
    assert!(!app.status.success());
    assert!(app.stdout.is_empty());
    assert!(String::from_utf8_lossy(&app.stderr).contains("division by zero"));
}

#[test]
fn specialized_integer_loop() {
    let dir = tempfile::tempdir().unwrap();
    let exe = dir.path().join("loop.exe");
    let result = build(Path::new("examples/hot-loop.nx"), &exe, &["--native"]);
    assert!(result.status.success(), "{result:?}");
    let app = Command::new(exe).output().unwrap();
    assert!(app.status.success());
    assert_eq!(
        String::from_utf8(app.stdout).unwrap().trim(),
        "500000500000"
    );
}

#[test]
fn branch_targets_inside_and_outside_loop() {
    let dir = tempfile::tempdir().unwrap();
    let exe = dir.path().join("branch.exe");
    let src = dir.path().join("branch.nx");
    fs::write(
        &src,
        r#"fn calc(limit:int)->int {
        let i=0;
        let x=7;
        if(limit>0){
            while(i<limit){
                x=x*3+1;
                if(x>=1000003){x=x-1000003;}
                if(x>=1000003){x=x-1000003;}
                if(i==999999){break;}
                i=i+1;
            }
        }
        return x;
    }
    fn main(){print(calc(0));print(calc(1000001));}"#,
    )
    .unwrap();
    let result = build(&src, &exe, &["--native"]);
    assert!(result.status.success(), "{result:?}");
    let app = Command::new(exe).output().unwrap();
    assert!(app.status.success());
    assert_eq!(
        String::from_utf8(app.stdout).unwrap().replace('\r', ""),
        "7\n666669\n"
    );
}

#[test]
fn heap_and_worker_parity() {
    let dir = tempfile::tempdir().unwrap();
    for example in [
        "native",
        "math",
        "typed-data",
        "worker-basic",
        "methods",
        "fit",
        "values",
        "invoices",
        "collections",
    ] {
        let src = format!("examples/{example}.nx");
        let exe = dir.path().join(format!("{example}.exe"));
        let result = build(Path::new(&src), &exe, &["--native"]);
        assert!(result.status.success(), "{example} {result:?}");
        let app = Command::new(exe).env("PATH", "").output().unwrap();
        let vm = Command::new(env!("CARGO_BIN_EXE_nexa"))
            .args(["run", &src, "--workers", "2", "--memory"])
            .output()
            .unwrap();
        assert!(
            vm.status.success() && app.status.success(),
            "{example} {vm:?} {app:?}"
        );
        assert!(String::from_utf8_lossy(&vm.stderr).contains("survivors=0"));
        assert_eq!(vm.stdout, app.stdout, "{example}");
    }
}
#[test]
fn reused_native_worker_alias_fails() {
    let dir = tempfile::tempdir().unwrap();
    let exe = dir.path().join("alias.exe");
    let src = dir.path().join("alias.nx");
    fs::write(
        &src,
        "fn main(){let a=async { 42 };let b=a;print(await {a});print(await {b});}",
    )
    .unwrap();
    let result = build(&src, &exe, &["--native"]);
    assert!(result.status.success(), "{result:?}");
    let app = Command::new(exe).output().unwrap();
    assert!(!app.status.success());
    assert!(app.stdout.is_empty());
    assert!(String::from_utf8_lossy(&app.stderr).contains("reused task handle"));
}
#[test]
fn closure_retains_shared_value_after_last_use() {
    let code = nexa_runtime::compiler::compile(
        r#"fn main(){
        let data=["ok"];
        let f=fn(){data[0]};
        print(data[0]);
        print(f());
    }"#,
    )
    .unwrap();
    let mut vm = nexa_runtime::Vm::new(1).unwrap();
    vm.enable_profile();
    assert_eq!(vm.run(&code).unwrap(), ["ok", "ok"]);
    let p = vm.take_profile().unwrap();
    drop(vm);
    assert!(p.early_releases > 0);
    assert_eq!(p.survivors(), 0);
}
