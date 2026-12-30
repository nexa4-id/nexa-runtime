use nexa_runtime::{compiler, Vm};

fn run(source: &str) -> Result<Vec<String>, String> {
    let code = compiler::compile(source)?;
    Ok(Vm::new(2).unwrap().run(&code)?.to_vec())
}

#[test]
fn checked_chains_read_old_slots_before_writing() {
    let source = "fn main(){let x=3;let y=2; x=x*y+x; y=x/2-y; print(x);print(y);print(6+x*y);}";
    assert_eq!(run(source).unwrap(), ["9", "2", "24"]);
}

#[test]
fn failed_chain_keeps_original_error_location() {
    for (expr, op) in [
        ("x * 2 + 9223372036854775807", '+'),
        ("x + 1 - 4", '+'),
        ("x * 2 / 0", '/'),
        ("x * 9223372036854775807", '*'),
    ] {
        let n = if expr.starts_with("x +") { i64::MAX } else { 2 };
        let src = format!("fn main(){{let x={n};x={expr};}}");
        let pos = src.find(op).unwrap();
        assert_eq!(
            run(&src).unwrap_err(),
            format!("arithmetic overflow or division by zero at offset {pos}")
        );
    }
}

#[test]
fn comparison_branches_match_integer_semantics() {
    for (op, truth) in [
        ("==", [false, true, false]),
        ("!=", [true, false, true]),
        ("<", [true, false, false]),
        ("<=", [true, true, false]),
        (">", [false, false, true]),
        (">=", [false, true, true]),
    ] {
        for (n, pass) in truth.into_iter().enumerate() {
            let src = format!(
                "fn main(){{let x={n};let y=1;if(x {op} y){{print(1);}}else{{print(0);}}}}"
            );
            assert_eq!(run(&src).unwrap(), [if pass { "1" } else { "0" }]);
        }
    }
}

#[test]
fn dynamic_types_and_shadowed_locals() {
    let src = r#"fn main(){let x=1;let y="before";y=x+2;x=x+0.5;
    if(x<2){let y="a"; y=y+"b";print(y);} print(x); print(y);}"#;
    assert_eq!(run(src).unwrap(), ["ab", "1.5", "3"]);
}

#[test]
fn parallel_loop_captures_are_independent() {
    let src="fn sum(n){let i=0;let s=0;while(i<n){i=i+1;if(i==3){continue;} if(i>5){break;} s=s+i;}return s;}
    fn main(){let n=8;let first=worker.submit {sum(n)};n=2;let second=worker.submit {sum(n)};print(worker.wait(second));print(worker.wait(first));}";
    assert_eq!(run(src).unwrap(), ["3", "12"]);
}
