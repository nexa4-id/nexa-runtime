use nexa_runtime::{compiler, Vm};

#[test]
fn portable_fallback() {
    let mut vm = Vm::with_jit(1).unwrap();
    let c = compiler::compile("fn main(){let i=0;let n=500;while(i<100){n=n/2;i=i+1;}print(n);}")
        .unwrap();
    assert_eq!(vm.run(&c).unwrap(), ["0"]);
    assert_eq!(vm.jit_stats().completed, 0);
    assert_eq!(vm.jit_stats().fallback, 1);
}

#[cfg(nexa_native)]
mod native {
    use super::*;
    #[test]
    fn comparisons_and_conditional_updates() {
        let mut native = Vm::with_jit(1).unwrap();
        let mut vm = Vm::new(1).unwrap();
        for cmp in ["==", "!=", "<", "<=", ">", ">="] {
            for op in ["+", "-"] {
                for cond in ["0", "limit"] {
                    for init in [-100, -3, 0, 3, 100] {
                        let src=format!("fn main(){{let limit=3;let x={init};let i=0;while(i<90){{x=x+1;if(x{cmp}{cond}){{x=x{op}2;}}i=i+1;}}print(x);}}");
                        let code = compiler::compile(&src).unwrap();
                        assert_eq!(native.run(&code), vm.run(&code), "{src}");
                    }
                }
            }
        }
        let stats = native.jit_stats();
        assert_eq!(stats.completed, 120);
        assert_eq!(stats.compiled, 24);
        assert_eq!(stats.hits, 96);
    }
    #[test]
    fn spill_slots_and_wide_constants() {
        let mut src = "fn main(){let i=0;let m=1;".to_string();
        for k in 2..32 {
            src += &format!("let v{k}={k};");
        }
        src += "while(i<100){";
        for k in 2..32 {
            src += &format!("v{k}=v{k}+m;");
        }
        src += "v31=v31+5000000000;v30=v30*m;v29=v29*1+1;v28=v28-v2;i=i+1;}";
        for k in 2..32 {
            src += &format!("print(v{k});");
        }
        src += "}";
        let code = compiler::compile(&src).unwrap();
        let mut native = Vm::with_jit(1).unwrap();
        let mut vm = Vm::new(1).unwrap();
        assert_eq!(native.run(&code), vm.run(&code));
        assert_eq!(native.jit_stats().completed, 1);
    }
    #[test]
    fn overflow_never_commits_and_keeps_offset() {
        for (init, update) in [
            ("1", "x=x*2+1;"),
            ("9223372036854775777", "x=x+1;"),
            ("-9223372036854775777", "x=x-1;"),
        ] {
            let src = format!(
                "fn main(){{let i=0;let x={init};while(i<100){{i=i+1;{update}}}print(x);}}"
            );
            let code = compiler::compile(&src).unwrap();
            let mut native = Vm::with_jit(1).unwrap();
            let err = Vm::new(1).unwrap().run(&code).unwrap_err();
            assert!(err.contains("overflow"));
            assert_eq!(native.run(&code).unwrap_err(), err);
            assert_eq!(native.jit_stats().bailouts, 1);
        }
    }
    #[test]
    #[cfg(target_arch = "x86_64")]
    fn speculative_overflow_is_not_a_language_error() {
        let src="fn main(){let x=9223372036854775807;let i=0;while(i<90){if(x<0){x=x+1;}i=i+1;}print(i);print(x);}";
        let mut native = Vm::with_jit(1).unwrap();
        assert_eq!(
            native.run(&compiler::compile(src).unwrap()).unwrap(),
            ["90", "9223372036854775807"]
        );
        assert_eq!(native.jit_stats().bailouts, 1);
    }
    #[test]
    fn worker_cache_and_nontrivial_control_flow() {
        let mut src="fn task(n){let i=0;let x=0;while(i<n){i=i+1;if(i==30){continue;}if(i>200){break;}if(i<40){x=x+i;}else{x=x-1;}}return x;}fn main(){".to_string();
        for n in 90..122 {
            src += &format!("let t{n}=worker.submit{{task({n})}};");
        }
        for n in 90..122 {
            src += &format!("print(worker.wait(t{n}));");
        }
        src += "}";
        let code = compiler::compile(&src).unwrap();
        let mut native = Vm::with_jit(8).unwrap();
        let mut vm = Vm::new(2).unwrap();
        assert_eq!(native.run(&code), vm.run(&code));
        assert_eq!(native.jit_stats().completed, 32);
        assert_eq!(native.jit_stats().compiled, 1);
        assert_eq!(native.jit_stats().hits, 31);
    }
    #[test]
    fn cache_is_bounded() {
        let mut vm = Vm::with_jit(1).unwrap();
        for n in 1..=130 {
            let code = compiler::compile(&format!(
                "fn main(){{let i=0;let x=0;while(i<50){{x=x+{n};i=i+1;}}print(x);}}"
            ))
            .unwrap();
            assert_eq!(vm.run(&code).unwrap(), [(n * 50).to_string()]);
        }
        let stats = vm.jit_stats();
        assert_eq!(stats.compiled, 128);
        assert_eq!(stats.fallback, 2);
    }
}

#[cfg(nexa_native)]
#[test]
fn repeated_inner_loop_guards_types_and_replays_overflow() {
    let program = include_str!("../examples/repeated-loop.nx").replace("60000", "4");
    let mut jit = Vm::with_jit(1).unwrap();
    assert_eq!(
        jit.run(&compiler::compile(&program).unwrap()).unwrap(),
        ["4512"]
    );
    assert_eq!(jit.jit_stats().completed, 4);
    assert_eq!(jit.jit_stats().hits, 3);
    for change in ["total = 1.5;", "total = 9223372036854775807;"] {
        let source = program.replace(
            "let i = 0;",
            &format!("if (batch == 1) {{ {change} }} let i = 0;"),
        );
        let code = compiler::compile(&source).unwrap();
        let mut plain = Vm::new(1).unwrap();
        let mut fast = Vm::with_jit(1).unwrap();
        assert_eq!(fast.run(&code), plain.run(&code));
    }
}
