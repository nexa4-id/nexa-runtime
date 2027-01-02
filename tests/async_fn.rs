use nexa_runtime::{compiler::compile_strict, Vm};
#[test]
fn native_tasks() {
    for src in [
        include_str!("../benchmarks/http/async.nx"),
        "async fn f(n:int)->int{return n+1;} fn main(){let t:task=f(41);print(await t);}",
        "async fn f(x){return x;} async fn g(x){return await f(x);} fn main(){print(await g(42));}",
    ] {
        let code = compile_strict(src).unwrap();
        assert_eq!(Vm::new(1).unwrap().run(&code).unwrap(), ["42"]);
    }
    for src in [
        "async fn main(){}",
        "async fn f(n:int)->int{return false;} fn main(){}",
        "async fn f(n){return n;} fn main(){print(await f());}",
    ] {
        assert!(compile_strict(src).is_err(), "{src}");
    }
}
