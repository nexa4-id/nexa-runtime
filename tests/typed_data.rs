use nexa_runtime::{
    compiler::{compile, compile_strict},
    Vm,
};

#[test]
fn generic_records_and_arrays() {
    let code = compile_strict(include_str!("../examples/typed-data.nx")).unwrap();
    for mut vm in [Vm::new(1).unwrap(), Vm::with_jit(1).unwrap()] {
        assert_eq!(vm.run(&code).unwrap(), ["demo", "49", "42", "5"]);
    }
}
#[test]
fn typed_numeric_jit_matches_vm() {
    let src="fn s(x:int,y:int)->int{let z:int=x*y;return z+1;} fn f(x:float)->float{let z:float=x*2.0;return z-1;}fn main(){print(s(6,7));print(f(1.5));}";
    let code = compile_strict(src).unwrap();
    let mut jit = Vm::with_jit(1).unwrap();
    assert_eq!(jit.run(&code).unwrap(), ["43", "2"]);
    if cfg!(nexa_native) {
        assert_eq!(jit.jit_stats().functions, 2);
        assert_eq!(jit.jit_stats().floats, 1);
    }
}
#[test]
fn reject_mismatched_annotations() {
    for src in [
        "struct Pair<T>{x:T,y:T} fn main(){let p=Pair(1,true);}",
        "struct Pair<T>{x:T,y:T} fn main(){let p:Pair<float>=Pair(1,2);}",
        "struct Pair<T>{x:T,y:T} fn main(){let p:Pair<int,int>=Pair(1,2);}",
        "struct Box<T>{x:T} fn main(){let p=Box(1);let wrong:bool=p.x;}",
        "struct Box<T>{x:T} fn main(){let p:Box=Box(1);}",
        "struct Bad<T>{x:int} fn main(){}",
        "struct Bad<T,T>{x:T} fn main(){}",
        "fn main(){let a:array<int>=[1,true];}",
        "fn main(){let a:array<array<int>>=[[false]];}",
        "fn main(){let a:array<int>=[1,2];let b:string=a[0];}",
        "fn main(){let a:array<int>=[1,2];a=append(a,true);}",
        "fn main(){let x:array<int,bool>=[];}",
        "fn main(){let x:int<float>=1;}",
        "fn get1<T>(a:array<T>)->T{return a[0];}fn main(){let n:float=get1([1,2]);}",
    ] {
        assert!(compile(src).is_err(), "{src}");
    }
}
#[test]
fn dynamic_records_checked_recursively() {
    let src="struct Pair<T>{a:T,b:T} fn read(p:Pair<array<int>>)->int{return p.a[0]+p.b[0];}fn main(){print(read(input()));}";
    let code = compile(src).unwrap();
    let mut vm = Vm::with_jit(1).unwrap();
    assert_eq!(
        vm.run_input(&code, r#"{"a":[20],"b":[22]}"#).unwrap(),
        ["42"]
    );
    for s in [
        r#"{"a":[1],"b":[2,false]}"#,
        r#"{"a":[1]}"#,
        "null",
        r#"{"a":2,"b":1}"#,
    ] {
        let err = vm.run_input(&code, s).unwrap_err();
        assert!(err.contains("type error"), "{err}");
    }
}
#[test]
fn nested_array_and_empty_values() {
    let code=compile_strict("fn f<T>(x:array<T>)->array<T>{return x;}fn main(){let a:array<array<int>>=[[1,2],[3,4]];let b:array<int>=f([]);print(a[1][0]);print(len(b));}").unwrap();
    assert_eq!(Vm::new(1).unwrap().run(&code).unwrap(), ["3", "0"]);
}
#[test]
fn jit_cannot_skip_runtime_guard() {
    for src in [
        "fn f(x:int)->int{return x+1;}fn main(){print(f(2));print(f(input()));}",
        "fn f(x)->int{return x+1;}fn main(){print(f(2));print(f(input()));}",
        "fn f(x){let y:int=x+1;return y;}fn main(){print(f(2));print(f(input()));}",
    ] {
        let code = compile(src).unwrap();
        let mut vm = Vm::new(1).unwrap();
        let mut jit = Vm::with_jit(1).unwrap();
        let err = vm.run_input(&code, "1.5").unwrap_err();
        assert!(err.contains("expects int"), "{err}");
        assert_eq!(jit.run_input(&code, "1.5").unwrap_err(), err);
    }
}
#[test]
fn inferred_element_binding_is_consistent() {
    let code = compile(
        "fn same<T>(items:array<T>,other:T)->T{return other;}fn main(){print(same(input(),4));}",
    )
    .unwrap();
    let mut vm = Vm::new(1).unwrap();
    for s in ["[1,2]", "[]"] {
        assert_eq!(vm.run_input(&code, s).unwrap(), ["4"]);
    }
    for s in ["[1,true]", "[true]"] {
        assert!(vm.run_input(&code, s).unwrap_err().contains("type error"));
    }
}

#[test]
fn numeric_bound_and_jit_specializations() {
    let source = r#"fn square<T: number>(x: T) -> T {return x*x;}
    fn main(){print(square(7));print(square(1.5));let bad=try {square(input())};print(bad.ok);}"#;
    let code = compile_strict(source).unwrap();
    let mut jit = Vm::with_jit(1).unwrap();
    assert_eq!(
        jit.run_input(&code, "false").unwrap(),
        ["49", "2.25", "false"]
    );
    if cfg!(nexa_native) {
        assert_eq!(jit.jit_stats().functions, 2);
    }
    for src in [
        "fn sq<T:number>(x:T)->T{return x*x;} fn main(){print(sq(true));}",
        "struct Num<T:number>{x:T} fn main(){let v:Num<bool>=Num(1);}",
        "struct Num<T:number>{x:T} fn main(){print(Num(false));}",
        "fn bad<T:missing>(x:T){}fn main(){}",
    ] {
        assert!(compile(src).is_err(), "{src}");
    }
}
#[test]
fn nested_empty_arrays_and_generic_fields() {
    let source="struct Pair<T:number>{a:T,b:T} fn sum<T:number>(p:Pair<T>)->T{return p.a+p.b;}fn main(){let data:array<array<int>>=[[],[1]];print(sum(Pair(data[1][0],2)));}";
    let code = compile_strict(source).unwrap();
    assert_eq!(Vm::new(1).unwrap().run(&code).unwrap(), ["3"]);
}
