use nexa_runtime::{
    compiler::{compile, compile_strict},
    Vm,
};

#[test]
fn calls_infer_independent_type_arguments() {
    let source = include_str!("../examples/generics.nx");
    for code in [compile(source).unwrap(), compile_strict(source).unwrap()] {
        for mut vm in [Vm::new(2).unwrap(), Vm::with_jit(2).unwrap()] {
            assert_eq!(vm.run(&code).unwrap(), ["42", "ready"]);
        }
    }
}

#[test]
fn rejects_wrong_types_and_unbound_variables() {
    for (src, msg) in [
        ("fn main(){let a:int=1.5;}", "expects int"),
        ("fn main(){let a:bool=true;a=42;}", "expects bool"),
        (
            "fn main(){let a:int=helper();} fn helper(){return false;}",
            "got bool",
        ),
        (
            "fn f(x:int)->string{return x;} fn main(){}",
            "expects string",
        ),
        (
            "fn f(x:int)->bool{if(x){return true;}}fn main(){}",
            "implicit return",
        ),
        (
            "fn f<T>(x:T,y:T)->T{return x;}fn main(){let n=3;print(f(n,true));}",
            "argument 2",
        ),
        (
            "fn id<T>(x:T)->T{return x;}fn main(){let y:float=id(42);}",
            "got int",
        ),
        (
            "fn f<T>(x:T)->T{return 1;}fn main(){}",
            "expects type parameter",
        ),
        (
            "fn f<T,U>(x:T,y:U)->T{return y;}fn main(){}",
            "expects type parameter",
        ),
        ("fn f<T,T>(x:T){}fn main(){}", "duplicate type"),
        ("fn f<T>(x:int){}fn main(){}", "cannot infer"),
        ("fn f(x:Missing){}fn main(){}", "unknown type"),
        (
            "fn f<T>(x:T)->T{return x;}fn main(){let y:T=1;}",
            "unknown type",
        ),
        (
            "fn f(x:int){return x;}fn main(){let work=async { f(false) };}",
            "argument 1",
        ),
        (
            "fn f(x:int){return x;}fn main(){let c=fn(){f(false)};}",
            "argument 1",
        ),
    ] {
        let err = compile(src).unwrap_err();
        assert!(err.contains(msg), "{src} => {err}");
    }
}

#[test]
fn shadowing_branching_and_recursion() {
    let src = r#"fn fact(n:int)->int{if(n<=1){return 1;}return n*fact(n-1);}
      fn id<T>(x:T)->T{return x;}
      fn wrap<U>(x:U)->U{let y:U=id(x);return y;}
      fn main(){let x:int=1; if(true){let x:string=wrap("hi");print(x);}
      while(x<5){x=x+1;}print(fact(wrap(x)));}"#;
    let code = compile_strict(src).unwrap();
    assert_eq!(Vm::with_jit(1).unwrap().run(&code).unwrap(), ["hi", "120"]);
}

#[test]
fn unknown_input_is_guarded_per_call() {
    let src =
        r#"fn same<T>(a:T,b:T)->T{return a;}fn main(){let r=try {same(input(),1)};print(r.ok);}"#;
    let code = compile(src).unwrap();
    for mut vm in [Vm::new(2).unwrap(), Vm::with_jit(2).unwrap()] {
        for (data, ok) in [
            ("5", "true"),
            ("false", "false"),
            ("3", "true"),
            ("null", "false"),
        ] {
            assert_eq!(vm.run_input(&code, data).unwrap(), [ok]);
        }
    }
    for src in [
        "fn f()->int{return input();}fn main(){print(f());}",
        "fn main(){let n:int=input();print(n);}",
        "fn main(){let n:int=1;n=input();print(n);}",
        "fn f<T>(x:T)->T{return input();}fn main(){print(f(3));}",
    ] {
        let code = compile(src).unwrap();
        assert!(Vm::with_jit(1)
            .unwrap()
            .run_input(&code, "true")
            .unwrap_err()
            .contains("expects int"));
    }
}

#[test]
fn optional_strict_analysis_preserves_dynamic_mode() {
    for src in [
        r#"fn main(){let a="x";print(a-1);}"#,
        "fn main(){let x=2;print(x(3));}",
        "fn main(){if(1.5){print(0);}}",
        "fn main(){let a=3;print(await {a});}",
    ] {
        assert!(compile(src).is_ok());
        assert!(compile_strict(src).is_err(), "{src}");
    }
}

#[test]
fn check_cli() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("sample.nx");
    std::fs::write(&file, "fn main(){let a=false;print(a+1);}").unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_nexa"))
        .arg("check")
        .arg(&file)
        .arg("--strict")
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("type error"));
}

#[test]
fn lexical_slots_are_not_reassignments() {
    let src = r#"fn main(){let n=5; if(n){let n="inner";print(n);} if(n){let x=false;print(x);}print(n);}"#;
    assert_eq!(
        Vm::new(1)
            .unwrap()
            .run(&compile_strict(src).unwrap())
            .unwrap(),
        ["inner", "false", "5"]
    );
    let src = r#"fn main(){let x=5; x="hello"; print(x);}"#;
    assert!(compile_strict(src).unwrap_err().contains("reassignment"));
    assert_eq!(
        Vm::new(1).unwrap().run(&compile(src).unwrap()).unwrap(),
        ["hello"]
    );
}
#[test]
fn different_calls_and_dynamic_guards() {
    let src = r#"fn id<T>(v:T)->T{return v;}
    fn main(){
      let a:array=id([3,4]);let m:map=id(put(map(),"key",2));
      let f:closure=id(fn(x){x+2});let t:task=async {id(7)};
      print(f(a[0]));print(m.key);print(await {t});
    }"#;
    let code = compile_strict(src).unwrap();
    assert_eq!(
        Vm::with_jit(2).unwrap().run(&code).unwrap(),
        ["5", "2", "7"]
    );
}
