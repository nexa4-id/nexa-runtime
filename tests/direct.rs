use std::{fs, process::Command};
#[test]
fn direct_images_match_host_and_handle_faults() {
    let dir = tempfile::tempdir().unwrap();
    for target in ["windows-x64", "linux-x64", "linux-arm64"] {
        for (n, body) in [
            include_str!("../examples/core-native.nx"),
            include_str!("../examples/bootstrap-recursion.nx"),
            "fn main(){print(1/0);}",
            "fn main(){print(9223372036854775807+1);}",
            "fn main(){print((-9223372036854775807-1)/(-1));}",
            "fn main(){print(9223372036854775807*2);}",
        ]
        .iter()
        .enumerate()
        {
            let source = dir.path().join("test.nx");
            fs::write(&source, body).unwrap();
            let out = dir.path().join(format!("{target}{n}.exe"));
            let p = Command::new(env!("CARGO_BIN_EXE_nexa"))
                .arg("build")
                .arg(&source)
                .args(["--direct", "--target", target, "--output"])
                .arg(&out)
                .output()
                .unwrap();
            assert!(p.status.success(), "{}", String::from_utf8_lossy(&p.stderr));
            let bytes = fs::read(&out).unwrap();
            match target {
                "windows-x64" => assert_eq!(&bytes[128..134], b"PE\0\0\x64\x86"),
                "linux-x64" => assert_eq!(&bytes[18..20], &[62, 0]),
                _ => assert_eq!(&bytes[18..20], &[183, 0]),
            }
            let host = match (std::env::consts::OS, std::env::consts::ARCH) {
                ("windows", "x86_64") => "windows-x64",
                ("linux", "aarch64") => "linux-arm64",
                ("linux", "x86_64") => "linux-x64",
                _ => "",
            };
            if host == target {
                let p = Command::new(out).output().unwrap();
                assert_eq!(p.status.code(), Some(i32::from(n >= 2)));
                let expected = match n {
                    0 => "66\n55\n60\n-9\n-12\n-9223372036854775808\n",
                    1 => "21\n720\n",
                    _ => "",
                };
                assert_eq!(p.stdout, expected.as_bytes());
            }
        }
    }
}
