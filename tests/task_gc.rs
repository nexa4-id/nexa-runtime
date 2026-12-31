use nexa_runtime::{compiler, Vm};

#[test]
fn collect_unreachable_tasks_preserving_callers_and_aliases() {
    let code = compiler::compile(include_str!("../examples/task-gc.nx")).unwrap();
    for mut vm in [Vm::new(1).unwrap(), Vm::with_jit(2).unwrap()] {
        vm.enable_profile();
        assert_eq!(vm.run(&code).unwrap(), ["42"]);
        let profile = vm.take_profile().unwrap();
        assert!(profile.task_sweeps >= 4);
        assert!(profile.reclaimed_tasks >= 240);
    }
}
#[test]
fn sweeping_keeps_operand_stack_and_rejects_reuse() {
    let src = r#"fn sum(a,b){return await {a}+await {b};}
    fn churn(){let i=0;while(i<150){let unused=async {i};i=i+1;}return async { 22 };}
    fn main(){print(sum(async {20},churn()));}"#;
    let code = compiler::compile(src).unwrap();
    let mut vm = Vm::new(1).unwrap();
    assert_eq!(vm.run(&code).unwrap(), ["42"]);
    let reuse = include_str!("../examples/task-gc.nx").replace(
        "return await { alias };",
        "return await { alias } + await { keep };",
    );
    assert!(vm
        .run(&compiler::compile(&reuse).unwrap())
        .unwrap_err()
        .contains("reused"));
}
