use nexa_runtime::{compiler, Vm};

fn run(src: &str) -> Result<Vec<String>, String> {
    let code = compiler::compile(src)?;
    let mut vm = Vm::new(1).unwrap();
    Ok(vm.run(&code)?.to_vec())
}

fn body(src: &str) -> Result<Vec<String>, String> {
    run(&format!("fn main() {{ {src} }}"))
}

#[test]
fn existing_examples() {
    assert_eq!(
        run(include_str!("../examples/worker-basic.nx")).unwrap(),
        ["42"]
    );
    assert_eq!(
        run(include_str!("../examples/control-flow.nx")).unwrap(),
        ["15"]
    );
}

#[test]
fn captures_values_and_calls_functions() {
    assert_eq!(
        run(include_str!("../examples/values.nx")).unwrap(),
        ["Halo, Nexa!", "Halo, Dunia!", "true", "true"]
    );
}

#[test]
fn unicode_and_escapes() {
    assert_eq!(
        body(r#"print("☕ // " + "東京\n\t\"\\"); print("");"#).unwrap(),
        ["☕ // 東京\n\t\"\\", ""]
    );
}

#[test]
fn rejects_bad_strings() {
    for s in [r#"print("oops);"#, r#"print("\z");"#] {
        assert!(body(s).unwrap_err().contains("offset"));
    }
}

#[test]
fn conditions_and_scope() {
    assert_eq!(body(r#"let x = true; while (x) { if (0) { print(0); } else { let x = "ok"; print(x); } x = false; } if (2) {print(x);} "#).unwrap(),["ok","false"]);
    assert!(body(r#"if ("yes") {print(1);}"#)
        .unwrap_err()
        .contains("condition"));
}

#[test]
fn typed_comparisons() {
    assert_eq!(body(r#"print("a" != "b");print(true == false);print(3 < 4);print(2 >= 3);print(1 <= 1);print(3 > 2);"#).unwrap(),["true","false","true","false","true","true"]);
}

#[test]
fn rejects_mixed_operators() {
    for expr in [r#""x" + 1"#, "false + true", "true == 1", r#""a" < "b""#] {
        let err = body(&format!("print({expr});")).unwrap_err();
        assert!(
            err.contains("invalid operands") && err.contains("offset"),
            "{err}"
        );
    }
}

#[test]
fn task_handle_is_single_use() {
    assert!(body("let t=worker.submit { 42 }; print(worker.wait(0));")
        .unwrap_err()
        .contains("invalid task"));
    assert!(body("let t=worker.submit { true }; let alias=t; print(worker.wait(t)); print(worker.wait(alias));").unwrap_err().contains("reused"));
}

#[test]
fn task_tables_are_isolated() {
    assert!(
        body("let t=worker.submit { 1 }; let u=worker.submit { t }; print(worker.wait(u));")
            .unwrap_err()
            .contains("task handle")
    );
}

#[test]
fn nested_worker_with_one_thread() {
    assert_eq!(
        body(
            r#"let t=worker.submit { worker.wait(worker.submit { "ok" }) };print(worker.wait(t));"#
        )
        .unwrap(),
        ["ok"]
    );
}

#[test]
fn worker_errors_are_reported() {
    assert!(
        body(r#"let t=worker.submit { "x" * 3 };print(worker.wait(t));"#)
            .unwrap_err()
            .contains("invalid operands")
    );
}

#[test]
fn recursion_and_checked_arithmetic() {
    assert_eq!(
        run("fn fact(n){if(n<=1){return 1;}return n*fact(n-1);} fn main(){print(fact(5));}")
            .unwrap(),
        ["120"]
    );
    for expr in ["9223372036854775807+1", "1/0"] {
        assert!(body(&format!("print({expr});"))
            .unwrap_err()
            .contains("overflow or division"));
    }
}
