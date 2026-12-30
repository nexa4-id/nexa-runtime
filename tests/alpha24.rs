use nexa_runtime::{compiler, package, Vm};
use std::{path::Path, process::Command};

fn check(src: &str, expected: &[&str]) {
    let code = compiler::compile_strict(src).unwrap();
    for mut vm in [Vm::new(1).unwrap(), Vm::with_jit(2).unwrap()] {
        assert_eq!(vm.run(&code).unwrap(), expected);
    }
}

#[test]
fn inheritance_and_contracts() {
    check(include_str!("../examples/objects.nx"), &["50", "42", "84"]);
    for src in [
        "interface A {fn x()->int;} class B implements A {} fn main(){}",
        "class A {fn x()->int{return 1;}} class B extends A {fn x()->string{return \"x\";}} fn main(){}",
        "class B extends Missing {} fn main(){}",
        "class A {x:int;} class B extends A {x:int;} fn main(){}",
        "interface X {fn draw()->int;} class B {} fn draw_one(x:X){} fn main(){let y=draw_one(B());}"
    ]{assert!(compiler::compile_strict(src).is_err(),"{src}");}
}

#[test]
fn recovery_is_lazy_and_scoped() {
    check(
        include_str!("../examples/exceptions.nx"),
        &["42", "zero divisor"],
    );
    check(
        r#"fn fail(){throw "failed";} fn main(){let msg="outside";print(try { 7 } catch(msg){fail()});print(try{fail()}catch(msg){msg});print(msg);}"#,
        &["7", "failed", "outside"],
    );
    check(
        r#"fn main(){let n=0;print(try{1/n}catch(e){42});}"#,
        &["42"],
    );
    let code = compiler::compile(r#"fn main(){throw "uncaught";}"#).unwrap();
    assert_eq!(Vm::new(1).unwrap().run(&code).unwrap_err(), "uncaught");
}

#[test]
fn namespace_and_import() {
    check(
        &package::bundle(Path::new("examples/modules.nx")).unwrap(),
        &["42"],
    );
    assert!(compiler::compile("module a {} module a {} fn main(){}").is_err());
    assert!(compiler::compile("module a {} fn main(){print(a.nope());}").is_err());
}

#[test]
fn wasm_has_no_toolchain_dependency() {
    let dir = tempfile::tempdir().unwrap();
    let output = dir.path().join("test.wasm");
    let build = || {
        Command::new(env!("CARGO_BIN_EXE_nexa"))
            .args(["build", "examples/hot-loop.nx", "--wasm", "--output"])
            .arg(&output)
            .env("PATH", "")
            .output()
            .unwrap()
    };
    assert!(build().status.success());
    let bytes = std::fs::read(&output).unwrap();
    assert!(bytes.starts_with(b"\0asm\x01\0\0\0"));
    assert!(!build().status.success());
    assert_eq!(std::fs::read(output).unwrap(), bytes);
}
