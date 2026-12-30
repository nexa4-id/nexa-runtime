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
        assert!(!build(Path::new("examples/worker-basic.nx"), &exe, args)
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
