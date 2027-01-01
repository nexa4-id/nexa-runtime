use nexa_runtime::{compiler, Vm};
fn compare(body: &str, args: &str, pairs: usize, error: bool) {
    let src = format!("fn f(p,a,b,c,d){{{body}}}fn main(){{print(f({args}));}}");
    let code = compiler::compile(&src).unwrap();
    let mut vm = Vm::new(1).unwrap();
    let mut jit = Vm::with_jit_options(1, None, true).unwrap();
    let expected = vm.run(&code);
    assert_eq!(expected.is_err(), error);
    assert_eq!(jit.run(&code), expected, "{src}");
    if cfg!(nexa_native) {
        let stats = jit.jit_stats();
        assert_eq!(stats.simd_pairs, pairs, "{src}");
        assert_eq!(stats.bailouts, usize::from(error));
        assert_eq!(stats.floats, usize::from(!error));
    }
}
const ARGS: &str = "0.0,7.25,-3.5,2.5,8.0";
#[test]
fn unaligned_sources_and_destination() {
    for op in ["+", "-", "*", "/"] {
        compare(
            &format!("let u=a{op}c;let v=b{op}d;return u-v;"),
            ARGS,
            1,
            false,
        );
    }
}
#[test]
fn dependencies_do_not_pack() {
    compare("let u=d+a;let v=u+b;return u-v;", ARGS, 0, false);
    compare("let u=a*c;let v=b+d;return u-v;", ARGS, 0, false);
    compare("let u=a*d;let v=b*c;return u-v;", ARGS, 0, false);
}
#[test]
fn pair_chain_uses_both_lanes() {
    compare(
        "let u=a*c;let v=b*d;let x=u+a;let y=v+b;return x-y;",
        ARGS,
        2,
        false,
    );
}
#[test]
fn invalid_lane_replays_first_error() {
    for args in [
        "0.0,1.0,2.0,0.0,1.0",
        "0.0,1.0,2.0,1.0,0.0",
        "0.0,1.0,2.0,0.0,0.0",
    ] {
        compare("let x=a/c;let y=b/d;return x+p;", args, 1, true);
    }
}
#[test]
fn final_slot_is_in_bounds() {
    let mut body = String::new();
    for i in 0..25 {
        body += &format!("let v{i}=a+c;");
    }
    body += "let x=a*c;let y=b*d;return y;";
    compare(&body, ARGS, 1, false);
}

#[test]
fn automatic_with_scalar_override() {
    let code = compiler::compile(include_str!("../examples/simd.nx")).unwrap();
    let mut vm = Vm::with_jit(1).unwrap();
    assert_eq!(vm.run(&code).unwrap(), ["10.5"]);
    assert_eq!(vm.jit_stats().simd_pairs, usize::from(cfg!(nexa_native)));
    let mut scalar = Vm::with_jit_options(1, None, false).unwrap();
    assert_eq!(scalar.run(&code).unwrap(), ["10.5"]);
    assert_eq!(scalar.jit_stats().simd_pairs, 0);
}

#[test]
fn loops_require_independent_non_overflowing_lanes() {
    let src = include_str!("../examples/vector-loop.nx");
    for (body, enabled) in [
        (src.to_owned(), true),
        (src.replace("b=b+2", "b=a+2"), false),
        (src.replace("a=2", "a=9223372036854775600"), false),
    ] {
        let code = compiler::compile(&body).unwrap();
        let mut jit = Vm::with_jit(1).unwrap();
        assert_eq!(jit.run(&code), Vm::new(1).unwrap().run(&code));
        assert_eq!(
            jit.jit_stats().vector_loops,
            usize::from(enabled && cfg!(all(nexa_native, target_arch = "x86_64")))
        );
    }
}
