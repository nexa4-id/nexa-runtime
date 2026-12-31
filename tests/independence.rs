use std::{
    fs,
    path::Path,
    process::{Command, Output},
};
fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_nexa"))
        .args(args)
        .output()
        .unwrap()
}
fn check(out: Output) -> Vec<u8> {
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    out.stdout
}
#[test]
fn bootstraps_own_source() {
    let out = check(cli(&["core", "--bootstrap"]));
    assert!(String::from_utf8_lossy(&out).contains("identical"));
}
fn build(src: &str, os: &str, path: &Path) -> Output {
    cli(&[
        "build",
        src,
        "--standalone",
        "--target",
        os,
        "--output",
        path.to_str().unwrap(),
    ])
}
#[test]
fn three_formats_and_host_execution() {
    let dir = tempfile::tempdir().unwrap();
    for src in ["examples/core-native.nx", "examples/bootstrap-recursion.nx"] {
        let expected = check(cli(&["run", src, "--workers", "1"]));
        assert_eq!(check(cli(&["core", src])), expected);
        for os in ["windows-x64", "linux-x64", "macos-x64"] {
            let path = dir.path().join(format!(
                "{}-{os}.exe",
                Path::new(src).file_stem().unwrap().to_str().unwrap()
            ));
            check(build(src, os, &path));
            let bytes = fs::read(&path).unwrap();
            let read = |i| u64::from_le_bytes(bytes[i..i + 8].try_into().unwrap());
            match os {
                "windows-x64" => {
                    assert_eq!(&bytes[128..134], b"PE\0\0\x64\x86");
                    assert_eq!(&bytes[1024..1028], &[72, 131, 228, 240]);
                }
                "linux-x64" => {
                    assert_eq!(&bytes[..4], b"\x7fELF");
                    assert_eq!(read(24) - read(80), 4096);
                    assert_eq!(read(96), bytes.len() as u64);
                }
                _ => {
                    assert_eq!(&bytes[..4], &[207, 250, 237, 254]);
                    assert_eq!(read(400), read(128) + 4096);
                    assert_eq!(read(152), bytes.len() as u64);
                }
            }
            if cfg!(target_arch = "x86_64")
                && ((cfg!(windows) && os == "windows-x64")
                    || (cfg!(target_os = "linux") && os == "linux-x64"))
            {
                let actual = check(Command::new(path).output().unwrap());
                assert_eq!(actual, expected);
            }
        }
    }
}
#[test]
fn reject_invalid_sources_and_unsafe_arithmetic() {
    let dir = tempfile::tempdir().unwrap();
    let src = dir.path().join("bad.nx");
    let out = dir.path().join("bad.exe");
    for body in [
        "print(x);",
        "print(missing(5));",
        "let x=1;let x=2;",
        "break;",
        "print(len(1,2));",
        "print(1+);",
    ] {
        fs::write(&src, format!("fn main(){{{body}}}")).unwrap();
        assert!(!cli(&["core", src.to_str().unwrap()]).status.success());
        assert!(!build(src.to_str().unwrap(), "linux-x64", &out)
            .status
            .success());
        assert!(!out.exists());
    }
    if cfg!(all(
        target_arch = "x86_64",
        any(target_os = "linux", windows)
    )) {
        for (index, expr) in [
            "1/0",
            "(-9223372036854775807-1)/(-1)",
            "9223372036854775807+1",
        ]
        .iter()
        .enumerate()
        {
            fs::write(&src, format!("fn main(){{print({expr});}}")).unwrap();
            let dest = dir.path().join(format!("err{index}.exe"));
            check(build(src.to_str().unwrap(), std::env::consts::OS, &dest));
            let exec = Command::new(&dest).output().unwrap();
            assert_eq!(exec.status.code(), Some(1));
            assert!(exec.stdout.is_empty());
        }
    }
}
