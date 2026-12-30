use nexa_runtime::{
    compiler::{compile, compile_strict},
    Vm,
};

#[test]
fn integration() {
    let code = compile_strict(include_str!("../examples/patterns.nx")).unwrap();
    for mut vm in [Vm::new(1).unwrap(), Vm::with_jit(1).unwrap()] {
        assert_eq!(vm.run(&code).unwrap(), ["42", "true"]);
    }
}

#[test]
fn lazy_scopes_and_worker_captures() {
    let src = r#"enum E { A(int), B(string), C }
    fn main(){
        let n=17;
        let v=E.A(4);
        let x=match v { E.A(n)=>async {n+2}, _=>async {1/0} };
        print(await {x});
        print(n);
        let y=E.C;
        print(match y {E.C=>4,_=>1/0});
        print(match (E.B("yes")) { E.B(text)=>text, _=>"no" });
    }"#;
    assert_eq!(
        Vm::new(2)
            .unwrap()
            .run(&compile_strict(src).unwrap())
            .unwrap(),
        ["6", "17", "4", "yes"]
    );
}
#[test]
fn rejected_patterns_and_types() {
    for s in [
        "enum E{A,B}fn main(){let e=E.A;print(match e {E.A=>1});}",
        "enum E{A}fn main(){let e=E.A;print(match e {E.A=>1,E.A=>2});}",
        "enum E{A}fn main(){let e=E.A;print(match e {_=>0,E.A=>1});}",
        "enum E{A(int)}fn main(){let e=E.A(true);}",
        "enum E{A(int)}fn main(){let e=E.A(1);print(match e {E.A(x)=>x});print(x);}",
        "enum E{A(int)}fn main(){let e=E.A(1);print(match e {E.A(x)=>unresolved(x)});}",
        "fn main(){let f=fn(x:int)->int{x};print(f(false));}",
        "fn main(){let f=fn(x:int)->bool{x};}",
        "fn main(){let f=fn(x:int)->int{x};print(f());}",
        "fn f<T:scalar>(x:T)->T{return x;}fn main(){print(f([1]));}",
    ] {
        assert!(compile(s).is_err(), "{s}");
    }
}
#[test]
fn runtime_guard_for_external_data() {
    let code=compile(r#"enum E{A(int)}fn main(){let f=fn(x:int)->int{x+1};let v=input();print(match v {E.A(n)=>f(n)});}"#).unwrap();
    let mut vm = Vm::with_jit(1).unwrap();
    assert_eq!(
        vm.run_input(&code, r#"{"tag":"E.A","value":41}"#).unwrap(),
        ["42"]
    );
    for bad in [
        r#"{"tag":"E.A","value":false}"#,
        r#"{"tag":"E.A"}"#,
        r#"{"tag":"Other.A","value":42}"#,
    ] {
        assert!(vm.run_input(&code, bad).is_err());
    }
    let code = compile("fn main(){let f=fn(x:int)->int{x};print(f(input()));}").unwrap();
    assert!(vm.run_input(&code, "false").is_err());
}

#[test]
fn old_match_function_stays_callable() {
    let code = compile("fn match(x){return x+1;} fn main(){print(match(2));}").unwrap();
    assert_eq!(Vm::new(1).unwrap().run(&code).unwrap(), ["3"]);
}
#[test]
fn compiled_bodies_are_shared() {
    use nexa_runtime::compiler::Instruction as I;
    let code = compile("fn main(){let f=fn(x){x+2};let t=async {f(1)};print(await {t});}").unwrap();
    let copy = code.clone();
    let (I::DefineFunction(_, _, a), I::DefineFunction(_, _, b)) = (&code[0], &copy[0]) else {
        panic!()
    };
    let mut count = 0;
    for (a, b) in a.iter().zip(b) {
        if let (I::Submit(left), I::Submit(right))
        | (I::Closure(_, _, left), I::Closure(_, _, right)) = (a, b)
        {
            assert!(std::sync::Arc::ptr_eq(left, right));
            count += 1;
        }
    }
    assert_eq!(count, 2);
}
