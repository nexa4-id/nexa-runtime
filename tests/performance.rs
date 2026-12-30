use nexa_runtime::{compiler, Vm, WorkerPool};
#[cfg(nexa_native)]
use std::process::Command;
fn run(src: &str) -> Result<Vec<String>, String> {
    let mut vm = Vm::new(4).unwrap();
    Ok(vm.run(&compiler::compile(src)?)?.to_vec())
}
#[test]
fn guards_and_mutable_bounds() {
    let src="fn main(){let end=100;let i=0;let x=0;while(i<end){x=x*2+1;if(x>=7){x=x-7;}i=i+1;}print(x);print(i);
    i=0;while(i<end){end=end-1;i=i+1;}print(i);print(end);}";
    assert_eq!(run(src).unwrap(), ["1", "100", "50", "50"]);
}
#[test]
fn counter_is_readable_and_aliases_work() {
    let src =
        "fn main(){let i=0;let x=1;let y=1;while(i<100){x=i*2+3;if(x>10){y=x-2;}i=i+1;}print(y);}";
    assert_eq!(run(src).unwrap(), ["199"]);
}
#[test]
fn long_loop_control_and_fallback() {
    let src="fn main(){let i=0;let s=0;while(i<200){i=i+1;if(i==25){continue;}if(i==100){break;}s=s+i;}print(s);}";
    assert_eq!(run(src).unwrap(), ["4925"]);
    let mixed = "fn main(){let i=0;let x=0;while(i<100){if(i==40){x=1.5;}x=x+1;i=i+1;}print(x);}";
    assert_eq!(run(mixed).unwrap(), ["61.5"]);
}
#[test]
fn arithmetic_bailout_preserves_position() {
    for (update, op) in [("x=x*2+1;", "*"), ("x=x/d;d=d-1;", "/")] {
        let src = format!("fn main(){{let d=30;let i=0;let x=1;while(i<100){{{update}i=i+1;}}}}");
        let err = run(&src).unwrap_err();
        assert!(
            err.contains(&format!("offset {}", src.find(op).unwrap())),
            "{err}"
        );
    }
}
#[test]
fn repeated_calls_workers_and_shadowing() {
    let src="fn count(n){let s=0;while(n>0){s=s+n;n=n-1;}return s;}
    fn main(){let x=0;let t=worker.submit {count(1000)};if(1){let x=count(100);print(x);}print(x);print(worker.wait(t));}";
    assert_eq!(run(src).unwrap(), ["5050", "0", "500500"]);
}
#[test]
fn old_handle_never_aliases_a_later_task() {
    let src="fn main(){let t=worker.submit{10};let a=t;print(worker.wait(t));let newer=worker.submit{30};print(worker.wait(a));}";
    assert!(run(src).unwrap_err().contains("reused"));
}
#[test]
fn pool_drains_queue_before_shutdown() {
    let jobs = {
        let p = WorkerPool::new(4).unwrap();
        (0..1000)
            .map(|n| p.submit(move || Ok(n)).unwrap())
            .collect::<Vec<_>>()
    };
    for (n, j) in jobs.into_iter().enumerate() {
        assert_eq!(j.wait().unwrap(), n);
    }
}
#[test]
#[cfg(nexa_native)]
fn optional_jit_matches_vm() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("test.nx");
    let src="fn mix(n){let i=0;while(i<5000){n=n*2+1;if(n>100){n=n-101;}i=i+1;}return n;}fn main(){print(mix(12));print(mix(33));}";
    std::fs::write(&path, src).unwrap();
    let call = |bench: bool| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_nexa"));
        cmd.arg("jit").arg(&path);
        if bench {
            cmd.arg("--bench");
        }
        cmd.output().unwrap()
    };
    let out = call(true);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(
        String::from_utf8(out.stdout).unwrap().trim(),
        run(src).unwrap().join("\n")
    );
    for src in [
        "fn main(){print(9007199254740991+1);}",
        "fn main(){print(true);}",
        "fn main(){print(2/1);}",
    ] {
        std::fs::write(&path, src).unwrap();
        assert!(!call(true).status.success());
        let fallback = call(false);
        assert!(fallback.status.success());
        assert_eq!(
            String::from_utf8(fallback.stdout).unwrap().trim(),
            run(src).unwrap()[0]
        );
    }
}
