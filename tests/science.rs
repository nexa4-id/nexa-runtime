use nexa_runtime::{compiler, Vm};
fn eval(expr: &str) -> Result<Vec<f64>, String> {
    let code = compiler::compile(&format!("fn main(){{print({expr});}}"))?;
    let mut vm = Vm::new(1).unwrap();
    let lines = vm.run(&code)?;
    Ok(serde_json::from_str(&lines[0]).unwrap())
}
#[test]
fn linear_algebra() {
    assert_eq!(
        eval("std.tensor.matmul([[1,2,3]],[[1,2],[3,4],[5,6]])[0]").unwrap(),
        [22., 28.]
    );
    assert_eq!(
        eval("std.tensor.transpose([[1,2],[3,4]])[1]").unwrap(),
        [2., 4.]
    );
    assert_eq!(
        eval("std.ai.dense([[1,2]],[[2],[1]],[1])[0]").unwrap(),
        [5.]
    );
    assert_eq!(
        eval("std.ai.mse_gradient([[1,2],[3,4]],[0,0],[1,2])").unwrap(),
        [-7., -10.]
    );
    assert_eq!(eval("std.ai.softmax([10000,10000])").unwrap(), [0.5, 0.5]);
    assert_eq!(
        eval("std.data.column([put(map(),\"a\",1)],\"a\")").unwrap(),
        [1.]
    );
}
#[test]
fn errors() {
    for e in [
        "std.tensor.matmul([[1,2]],[[1]])",
        "std.tensor.shape([[2],[3,4]])",
        "std.ai.softmax([])",
        "std.tensor.shape([[]])",
        "std.ai.dense([[1]],[[2]],[1,2])",
    ] {
        assert!(eval(e).is_err(), "{e}");
    }
}

#[test]
fn autodiff_shared_inputs() {
    assert_eq!(
        eval(r#"std.ai.grad([3,2],[["mul",0,0],["mul",2,1],["add",3,0]])"#).unwrap(),
        [13., 9.]
    );
    assert_eq!(eval(r#"std.ai.grad([0],[["sigmoid",0]])"#).unwrap(), [0.25]);
    for bad in [
        r#"std.ai.grad([1],[[]])"#,
        r#"std.ai.grad([1],[["add",0,1]])"#,
        r#"std.ai.grad([1],[["unknown",0]])"#,
    ] {
        assert!(eval(bad).is_err());
    }
}
