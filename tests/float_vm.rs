use nexa_runtime::{compiler, Vm};

fn run(source: &str) -> Result<Vec<String>, String> {
    let code = compiler::compile(source)?;
    Ok(Vm::new(2).unwrap().run(&code)?.to_vec())
}

#[test]
fn float_chains_preserve_order_aliases_and_type_changes() {
    let program = r#"fn main(){
        let x=1.25; let y=2; x=x*y+x; print(x);
        x=x/2.5-1; print(x); y=x+0.75; print(y);
        let z=0.0; z=z* -1.0; print(z);
        let rounded=1.0; rounded=rounded+9007199254740992.0-9007199254740992.0;
        print(rounded);
    }"#;
    assert_eq!(run(program).unwrap(), ["3.75", "0.5", "1.25", "-0", "0"]);
}

#[test]
fn float_branch_and_assignment_match_the_stack_evaluator() {
    for op in ["==", "!=", "<", "<=", ">", ">="] {
        for rhs in ["0.25", "0.5", "1", "2.0"] {
            let src = format!("fn main(){{let x=0.5;let y={rhs};print(x{op}y);if(x{op}y){{print(true);}}else{{print(false);}}}}");
            let lines = run(&src).unwrap();
            assert_eq!(lines[0], lines[1], "{src}");
        }
    }
    for expr in ["x+1.0", "x/2+x", "x*0.25-3", "x+9007199254740992"] {
        let src = format!("fn main(){{let x=0.5;print({expr});x={expr};print(x);}}");
        let lines = run(&src).unwrap();
        assert_eq!(lines[0], lines[1], "{src}");
    }
}

#[test]
fn errors_preserve_the_failing_operator_offset() {
    for (expr, op, message) in [
        ("x*2.0/0.0", '/', "float overflow or division by zero"),
        (
            "x-1+9007199254740993",
            '+',
            "expected a number representable as f64",
        ),
    ] {
        let src = format!("fn main(){{let x=0.5;x={expr};}}");
        let pos = src.find(op).unwrap();
        assert_eq!(run(&src).unwrap_err(), format!("{message} at offset {pos}"));
    }
}

#[test]
fn worker_signals_have_separate_accumulators() {
    assert_eq!(
        run(include_str!("../examples/parallel-energy.nx")).unwrap(),
        ["7.75"]
    );
}
