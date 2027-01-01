use nexa_runtime::{compiler::compile, vm::PreparedProgram, Vm};
use serde_json::json;
use std::sync::Arc;

#[test]
fn prepared_requests_match_text_and_recover_from_bad_input() {
    let code = compile("fn main(){let data=input();print(data[0]+input()[1]);}").unwrap();
    let program = PreparedProgram::new(code.clone()).unwrap();
    let mut vm = Vm::new(1).unwrap();
    for value in [
        json!([1, 2]),
        json!([]),
        json!([4, 8]),
        json!(null),
        json!([9, 1]),
    ] {
        let expected = vm
            .run_input(&code, &value.to_string())
            .map(|s| s.to_owned());
        let actual = vm.run_json(&program, value).map(|s| s.to_owned());
        assert_eq!(actual, expected);
    }
}

#[test]
fn prepared_workers_do_not_share_inputs() {
    let code =
        compile("fn main(){let task=worker.submit { input() };print(worker.wait(task));}").unwrap();
    let program = Arc::new(PreparedProgram::new(code).unwrap());
    let threads: Vec<_> = (0..4)
        .map(|i| {
            let program = program.clone();
            std::thread::spawn(move || {
                let mut vm = Vm::new(1).unwrap();
                for j in 0..32 {
                    let id = i * 100 + j;
                    assert_eq!(vm.run_json(&program, json!(id)).unwrap(), [id.to_string()]);
                }
            })
        })
        .collect();
    for thread in threads {
        thread.join().unwrap();
    }
}

#[test]
fn unused_input_is_lazy_and_invalid_numbers_fail_on_access() {
    let mut vm = Vm::new(1).unwrap();
    let p = PreparedProgram::new(compile("fn main(){ print(42); }").unwrap()).unwrap();
    assert_eq!(vm.run_json(&p, json!(u64::MAX)).unwrap(), ["42"]);
    let p = PreparedProgram::new(compile("fn main(){print(input());}").unwrap()).unwrap();
    assert!(vm.run_json(&p, json!(u64::MAX)).is_err());
    assert_eq!(vm.run_json(&p, json!(99)).unwrap(), ["99"]);
}
