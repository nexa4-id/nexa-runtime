use nexa_runtime::{compiler, Vm};

#[test]
fn field_reads_match_instrumented_execution() {
    for source in [
        r#"struct Row {amount:int} fn main(){let r=Row(21);print(r.amount+r.amount);}"#,
        r#"fn main(){let r=put(map(),"key",[1,2]);print(r["key"][1]);}"#,
        r#"fn main(){let r=map();print(r["missing"]);}"#,
    ] {
        let code = compiler::compile(source).unwrap();
        let mut plain = Vm::new(1).unwrap();
        let mut measured = Vm::new(1).unwrap();
        measured.enable_profile();
        assert_eq!(plain.run(&code), measured.run(&code));
    }
}
