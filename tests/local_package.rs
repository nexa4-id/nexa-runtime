use std::{fs, process::Command};
#[test]
fn install_and_import() {
    let dir = std::env::temp_dir().join(format!("nexa-lib-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let source = fs::canonicalize("examples/lib/model.nx").unwrap();
    let install = |id: &str| {
        Command::new(env!("CARGO_BIN_EXE_nexa"))
            .current_dir(&dir)
            .arg("install")
            .arg(&source)
            .arg(id)
            .output()
            .unwrap()
            .status
            .success()
    };
    assert!(!install("../model@1.0.0"));
    assert!(install("model@1.0.0"));
    assert!(!install("model@1.0.0"));
    fs::write(
        dir.join("main.nx"),
        r#"import "packages/model@1.0.0.nx";
fn main(){print(predict([2,4]).score);}"#,
    )
    .unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_nexa"))
        .current_dir(&dir)
        .args(["run", "main.nx", "--workers", "1"])
        .output()
        .unwrap();
    assert!(result.status.success());
    assert_eq!(String::from_utf8(result.stdout).unwrap().trim(), "0.5");
    for name in ["packages/model@1.0.0.nx", "main.nx"] {
        fs::remove_file(dir.join(name)).unwrap();
    }
    fs::remove_dir(dir.join("packages")).unwrap();
    fs::remove_dir(dir).unwrap();
}
