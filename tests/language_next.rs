use nexa_runtime::{compiler::compile, Vm};
#[test]
fn combined() {
    let code = compile(include_str!("../examples/language.nx")).unwrap();
    for mut vm in [Vm::new(2).unwrap(), Vm::with_jit(2).unwrap()] {
        assert_eq!(vm.run(&code).unwrap(), ["State.Ready", "42", "false"]);
    }
}
#[test]
fn closure_lifetime_and_errors() {
    let code=compile(r#"fn make(x){return fn(y){x+y};} fn main(){let inc=make(1);let r=try {inc(3)};print(r["value"]);let bad=try {inc()};print(bad["ok"]);}"#).unwrap();
    assert_eq!(Vm::new(1).unwrap().run(&code).unwrap(), ["4", "false"]);
}
#[test]
fn validate_nested_expressions() {
    for src in [
        "enum Mode{A,A}fn main(){}",
        "enum Mode{A}fn main(){print(Mode.B);}",
        "fn main(){let f=fn(a,a){a};}",
        "fn main(){let x=try {missing()};}",
        "fn main(){let f=fn(x){missing(x)};}",
    ] {
        assert!(compile(src).is_err(), "{src}");
    }
}
