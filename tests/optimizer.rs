use nexa_runtime::{
    compiler::{compile, Instruction as I},
    Vm,
};

#[test]
fn checked_folding_and_dead_tail() {
    let code = compile("fn main(){print(2+3*4);return 1;print(999);}").unwrap();
    let I::DefineFunction(_, _, body) = &code[0] else {
        panic!()
    };
    assert!(matches!(
        body.as_slice(),
        [I::Const(14), I::Print, I::Const(1), I::Return]
    ));
    assert!(compile("fn main(){return 0;unknown();}").is_err());
    for x in ["1/0", "9223372036854775807+1"] {
        let code = compile(&format!("fn main(){{print({x});}}")).unwrap();
        assert!(Vm::new(1).unwrap().run(&code).is_err());
    }
}
#[test]
fn branches_after_folding() {
    let code=compile("fn main(){let i=0;while(i<1+3){i=i+1;if(i==1+1){continue;}if(i==3){print(7*8);}else{print(i);}}}").unwrap();
    assert_eq!(Vm::new(1).unwrap().run(&code).unwrap(), ["1", "56", "4"]);
}
#[test]
fn inline_and_reuse_preserve_results() {
    for args in ["4,5", "2.5,3.0", "9223372036854775807,1"] {
        let code=compile(&format!("fn twice(x){{return x*2;}} fn f(a,b){{let c=twice(a);let d=c-b;return d+c*a;}}fn main(){{print(f({args}));}}")).unwrap();
        let mut vm = Vm::new(1).unwrap();
        let mut jit = Vm::with_jit(1).unwrap();
        assert_eq!(jit.run(&code), vm.run(&code));
        if cfg!(nexa_native) && !args.starts_with('9') {
            assert_eq!(jit.jit_stats().functions, 1);
        }
    }
}
#[test]
fn frame_reuse_drops_prior_values() {
    let code=compile("fn f(a,b){let x=a+b;return x;}fn g(a){let x=a*2;return x;} fn main(){print(f(1,2));print(g(7));print(f(4,5));}").unwrap();
    assert_eq!(Vm::new(1).unwrap().run(&code).unwrap(), ["3", "14", "9"]);
}

#[test]
fn array_api() {
    let code = compile("fn main(){print(std.math.multiply([2,3,4,5,6],[1,2,3,4,5]));}").unwrap();
    let mut vm = Vm::new(1).unwrap();
    let output = vm.run(&code).unwrap();
    assert_eq!(
        serde_json::from_str::<Vec<f64>>(&output[0]).unwrap(),
        [2., 6., 12., 20., 30.]
    );
}
