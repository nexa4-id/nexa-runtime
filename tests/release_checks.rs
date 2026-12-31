use nexa_runtime::{compiler::compile, Vm};
#[test]
fn stable_examples_match_across_engines() {
    for (source, expected) in [
        (
            include_str!("../examples/native.nx"),
            vec!["17", "4.5", "30"],
        ),
        (include_str!("../examples/simd.nx"), vec!["10.5"]),
        (
            include_str!("../examples/language.nx"),
            vec!["State.Ready", "42", "false"],
        ),
        (include_str!("../examples/service.nx"), vec!["42"]),
        (include_str!("../examples/patterns.nx"), vec!["42", "true"]),
    ] {
        let code = compile(source).unwrap();
        for mut vm in [
            Vm::new(2).unwrap(),
            Vm::with_jit_options(2, None, true).unwrap(),
        ] {
            assert_eq!(vm.run_input(&code, r#"{"a":17,"b":25}"#).unwrap(), expected);
        }
    }
}
#[test]
fn compiler_mutations_do_not_panic() {
    // Compile only. Mutants may change loop termination.
    let mut state = 712367u32;
    let mut next = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        state as usize
    };
    let chars = b"<>!=[]{}()/.; ,012fx\"-+*";
    for source in [
        include_str!("../examples/language.nx"),
        include_str!("../examples/science.nx"),
        include_str!("../examples/hot-loop.nx"),
        include_str!("../examples/generics.nx"),
        include_str!("../examples/typed-data.nx"),
        include_str!("../examples/patterns.nx"),
    ] {
        for _ in 0..1024 {
            let mut buf = source.as_bytes().to_vec();
            let pos = next() % buf.len();
            let ch = chars[next() % chars.len()];
            match next() % 3 {
                0 => buf[pos] = ch,
                1 => buf.insert(pos, ch),
                _ => {
                    buf.remove(pos);
                }
            }
            if let Ok(s) = std::str::from_utf8(&buf) {
                let _ = compile(s);
                let _ = nexa_runtime::compiler::compile_strict(s);
            }
        }
    }
}
#[test]
fn builtin_names_are_unique() {
    let mut names = std::collections::HashSet::new();
    for (name, _) in nexa_runtime::standard_functions() {
        assert!(names.insert(name), "{name}");
    }
}
