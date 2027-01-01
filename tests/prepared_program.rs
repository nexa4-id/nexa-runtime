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

#[test]
fn rest_reply_matches_normal_output_and_preserves_aliases() {
    let code = compile(
        r#"fn main(){
        let initial=input();
        let changed=put(initial,"k",42);
        let a=[1,2];
        let b=std.array.append(a,3);
        let body=[initial,changed,a,b];
        print(std.json.stringify(std.map.put(put(map(),"status",200),"body",body)));
    }"#,
    )
    .unwrap();
    let p = PreparedProgram::new(code).unwrap();
    let mut vm = Vm::new(1).unwrap();
    let input = json!({"k":1,"name":"東京"});
    let expected = json!({"status":200,"body":[input,{"k":42,"name":"東京"},[1,2],[1,2,3]]});
    let reply = vm.run_json_reply(&p, input.clone()).unwrap();
    assert_eq!(reply, expected);
    assert_eq!(vm.run_json(&p, input).unwrap(), [expected.to_string()]);
}

#[test]
fn rest_requires_one_output_and_recovers_after_failure() {
    let mut vm = Vm::new(1).unwrap();
    for source in [
        "fn main(){return 0;}",
        r#"fn main(){print("invalid");}"#,
        "fn main(){print(input());print(input());}",
        "fn main(){print(42);print(std.json.stringify(input()));}",
        "fn main(){print(std.json.stringify(input()));print(42);}",
    ] {
        let p = PreparedProgram::new(compile(source).unwrap()).unwrap();
        assert!(vm
            .run_json_reply(&p, json!({"status":200,"body":[]}))
            .is_err());
    }
    let p = PreparedProgram::new(compile("fn main(){print(input());}").unwrap()).unwrap();
    let expected = json!({"status":201,"body":null});
    for value in [expected.clone(), json!(expected.to_string())] {
        assert_eq!(vm.run_json_reply(&p, value).unwrap(), expected);
    }
}
