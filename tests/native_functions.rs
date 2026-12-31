use nexa_runtime::{compiler, Vm};
const NATIVE: bool = cfg!(nexa_native);

#[test]
fn specialize_per_type() {
    let code = compiler::compile(include_str!("../examples/native.nx")).unwrap();
    let mut vm = Vm::with_jit(2).unwrap();
    assert_eq!(vm.run(&code).unwrap(), ["17", "4.5", "30"]);
    let s = vm.jit_stats();
    assert_eq!(
        (s.functions, s.floats),
        if NATIVE { (2, 1) } else { (0, 0) }
    );
}
#[test]
fn differential_calls() {
    for (body, args, count) in [
        ("let y=x+1.5; x=y*x;return (x-y)/2.0;", "4.5", 1),
        ("let y=x+1; x=y*x;return x-y;", "-15", 1),
        ("return -x;", "5", 1),
        ("return -x;", "0.0", 1),
        ("return -(x*2.0);", "1.25", 1),
        ("return -x;", "-9223372036854775807-1", 0),
        ("return x/2;", "7", 0),
        ("if(x){return x+1;}return 0;", "5", 0),
        ("return x+1;", "9223372036854775807", 0),
        ("return 1.0/x;", "0.0", 0),
        ("let y=1.0/x;return 1.0/y;", "0.0", 0),
        ("return x+9007199254740993;", "1.0", 0),
    ] {
        let src = format!("fn f(x){{{body}}}fn main(){{print(f({args}));}}");
        let code = compiler::compile(&src).unwrap();
        let mut jit = Vm::with_jit(1).unwrap();
        let mut vm = Vm::new(1).unwrap();
        assert_eq!(jit.run(&code), vm.run(&code), "{src}");
        assert_eq!(
            jit.jit_stats().functions,
            if NATIVE { count } else { 0 },
            "{src}"
        );
    }
}
#[test]
fn worker_specializations() {
    let code=compiler::compile("fn f(x,y){return x*y+1;}fn main(){let a=worker.submit{f(2,3)};let b=worker.submit{f(4,5)};print(f(1.5,2));print(worker.wait(a));print(worker.wait(b));}").unwrap();
    let mut jit = Vm::with_jit(2).unwrap();
    assert_eq!(jit.run(&code).unwrap(), ["4", "7", "21"]);
    if NATIVE {
        assert_eq!(jit.jit_stats().functions, 2);
        assert_eq!(jit.jit_stats().compiled, 1);
    }
}
#[test]
fn cache_validates_image() {
    use std::fs;
    if !NATIVE {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let code = compiler::compile("fn f(x){return x+1;}fn main(){print(f(2));}").unwrap();
    let run = |path: &std::path::Path| {
        let mut jit = Vm::with_jit_cache(1, path).unwrap();
        assert_eq!(jit.run(&code).unwrap(), ["3"]);
        jit.jit_stats()
    };
    assert_eq!(run(dir.path()).disk_writes, 1);
    assert_eq!(run(dir.path()).disk_hits, 1);
    let first = |p: &std::path::Path| fs::read_dir(p).unwrap().next().unwrap().unwrap().path();
    let file = first(&first(dir.path()));
    let mut data = fs::read(&file).unwrap();
    data[0] ^= 1;
    fs::write(&file, data).unwrap();
    assert_eq!(run(dir.path()).disk_rejects, 1);
    assert_eq!(run(&file).disk_rejects, 1);
}
