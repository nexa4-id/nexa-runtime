use nexa_runtime::{compiler, database, Vm};
use serde_json::json;
use std::process::Command;

#[test]
fn strict_generic_receivers_and_missing_fields() {
    let code = compiler::compile_strict(include_str!("../examples/methods.nx")).unwrap();
    for mut vm in [Vm::new(1).unwrap(), Vm::with_jit(2).unwrap()] {
        assert_eq!(vm.run(&code).unwrap(), ["25", "42", "Nexa"]);
    }
    let typo = include_str!("../examples/methods.nx").replace("swap().left", "swap().bad");
    assert!(compiler::compile_strict(&typo)
        .unwrap_err()
        .contains("unknown field"));
    let mismatch =
        include_str!("../examples/methods.nx").replace("labels.swap().right", "labels.total()");
    assert!(compiler::compile_strict(&mismatch).is_err());
    assert!(compiler::compile("fn main(){print(1.missing());}").is_err());
}

#[test]
fn model_learns_in_nexa() {
    let code = compiler::compile_strict(include_str!("../examples/fit.nx")).unwrap();
    for mut vm in [Vm::new(1).unwrap(), Vm::with_jit(2).unwrap()] {
        let lines = vm.run(&code).unwrap();
        assert_eq!(lines.len(), 3);
        for (v, expected) in lines.iter().zip([2., 1., 7.]) {
            assert!((v.parse::<f64>().unwrap() - expected).abs() < 1e-10);
        }
    }
}

#[test]
fn sqlite_roundtrip_and_invalid_inputs() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("example.sqlite");
    let path = db.to_str().unwrap();
    database::execute(path, "CREATE TABLE data(name, price, n, valid, note)", &[]).unwrap();
    let values = [
        json!("Nexa ' café\0end"),
        json!(1.25),
        json!(i64::MAX),
        json!(true),
        json!(null),
    ];
    let result = database::execute(path, "INSERT INTO data VALUES(?,?,?,?,?)", &values).unwrap();
    assert_eq!(result["changes"], 1);
    let result = database::execute(path, "SELECT * FROM data WHERE name=?", &values[..1]).unwrap();
    assert_eq!(
        result["rows"],
        json!([[values[0], 1.25, i64::MAX, 1, null]])
    );
    for bad in [
        "SELECT ?",
        "SELECT 1; SELECT 2",
        "SELECT x'ff'",
        "SELECT missing",
        "",
    ] {
        assert!(database::execute(path, bad, &[]).is_err(), "{bad}");
    }
    assert!(database::execute(path, "SELECT ?", &[json!([1])]).is_err());
    assert!(database::execute(path, "SELECT ?", &[json!(u64::MAX)]).is_err());
}

#[test]
fn jit_image_without_build_toolchain() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("loop.exe");
    let cli = env!("CARGO_BIN_EXE_nexa");
    let build = Command::new(cli)
        .args(["build", "examples/hot-loop.nx", "--jit", "--output"])
        .arg(&file)
        .env("RUSTC", "missing-rustc")
        .env("PATH", "")
        .output()
        .unwrap();
    assert!(build.status.success(), "{build:?}");
    let result = Command::new(&file)
        .arg("--stats")
        .current_dir(dir.path())
        .env("PATH", "")
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    assert_eq!(
        String::from_utf8_lossy(&result.stdout).trim(),
        "500000500000"
    );
    assert!(String::from_utf8_lossy(&result.stderr).contains("native completed="));
    assert!(!Command::new(cli)
        .args(["build", "examples/hot-loop.nx", "--jit", "--native"])
        .output()
        .unwrap()
        .status
        .success());
}
