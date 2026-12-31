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

#[test]
fn short_frames_release_orphans_and_preserve_returned_aliases() {
    let source = r#"
fn spawn() { let lost = async { 9 }; let keep = async { 20 }; let alias = keep; return alias; }
fn pass(t) { let ignored = async { 42 }; return t; }
fn main() {
    let held = async { 22 };
    let x = pass(spawn());
    print(await { x } + await { held });
}"#;
    let mut vm = Vm::new(1).unwrap();
    vm.enable_profile();
    assert_eq!(vm.run(&compiler::compile(source).unwrap()).unwrap(), ["42"]);
    assert_eq!(vm.take_profile().unwrap().reclaimed_tasks, 2);
}

#[test]
fn nursery_survivors_are_rechecked_during_major_collection() {
    let code = compiler::compile(
        r#"fn main(){
        let anchor=async {42};let i=0;
        while(i<520){let tmp=async {i};i=i+1;}
        print(await {anchor});
    }"#,
    )
    .unwrap();
    let mut vm = Vm::new(1).unwrap();
    vm.enable_profile();
    assert_eq!(vm.run(&code).unwrap(), ["42"]);
    let p = vm.take_profile().unwrap();
    assert_eq!((p.minor_collections, p.major_collections), (7, 1));
    assert!(p.promoted_tasks >= 8 && p.reclaimed_tasks >= 509 && p.peak_pending <= 79);
}

#[test]
fn loop_sweep_preserves_aliases_and_roots_on_exit_paths() {
    let src = r#"fn main(){
        let saved=["ok"];let alias=saved;let i=0;
        while(i<64){let discarded=[i];let text="unused";i=i+1;if(i==48){print(alias[0]);}}
        print(saved[0]);
    }"#;
    let mut vm = Vm::new(1).unwrap();
    vm.enable_profile();
    assert_eq!(
        vm.run(&compiler::compile(src).unwrap()).unwrap(),
        ["ok", "ok"]
    );
    let p = vm.take_profile().unwrap();
    drop(vm);
    assert!(p.heap_sweeps >= 1 && p.released_roots >= 2);
    assert_eq!(p.survivors(), 0);
}

#[test]
fn generations_trace_across_pages_and_demote_changed_slots() {
    let mut src = String::from("fn main(){let anchor=[42];");
    for i in 0..80 {
        src += &format!("let discarded{i}=[{i}];");
    }
    src+="let changing=[0];let i=0;while(i<150){if(i==40){changing=[9];}i=i+1;}print(anchor[0]);print(changing[0]);}";
    let mut vm = Vm::new(1).unwrap();
    vm.enable_profile();
    assert_eq!(
        vm.run(&compiler::compile(&src).unwrap()).unwrap(),
        ["42", "9"]
    );
    let p = vm.take_profile().unwrap();
    assert!(
        p.heap_major > 0 && p.heap_minor >= 7 && p.promoted_roots >= 3 && p.released_roots >= 80
    );
}
