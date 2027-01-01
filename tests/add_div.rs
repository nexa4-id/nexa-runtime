use nexa_runtime::{compiler::compile, Vm};

#[test]
fn checked_quotient_accumulation() {
    for (base, numerator, divisor, expected) in [(7, -11, 3, -293), (-1, -11, -3, 299)] {
        let code = compile(&format!("fn main(){{let a={base};let b={numerator};let c={divisor};let i=0;while(i<100){{a=a+b/c;i=i+1;}}print(a);}}")).unwrap();
        assert_eq!(
            Vm::new(1).unwrap().run(&code).unwrap(),
            [expected.to_string()]
        );
    }
    for expr in ["a+b/c", "a+a/2"] {
        let code = compile(&format!("fn main(){{let a=1000000000000;let b=1;let c=50;let i=0;while(i<100){{a={expr};c=c-1;i=i+1;}}print(a);}}")).unwrap();
        assert!(Vm::new(1).unwrap().run(&code).is_err());
    }
}
