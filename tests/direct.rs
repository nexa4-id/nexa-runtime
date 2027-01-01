use std::{fs, process::Command};
#[test]
fn direct_images_match_host_and_handle_faults() {
    let dir = tempfile::tempdir().unwrap();
    for target in ["windows-x64", "linux-x64", "linux-arm64", "macos-arm64"] {
        for (n, body) in [
            include_str!("../examples/core-native.nx"),
            include_str!("../examples/bootstrap-recursion.nx"),
            "fn sub(a,b,c,d){let x=d; if(x>=3){x=x-3;}return x+a+b+c;} fn main(){let a=1;let b=2;let c=3;let d=4;print(sub(7,8,9,d));print(a+b+c+d);let x=-9223372036854775807-1;if(x>=1){x=x-1;}print(x);}",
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
                "macos-arm64" => {
                    assert_eq!(&bytes[..8], &[207,250,237,254,12,0,0,1]);
                    let read = |i| u32::from_le_bytes(bytes[i..i+4].try_into().unwrap()) as usize;
                    let mut at = 32;
                    let mut entry = 0;
                    for _ in 0..read(16) {
                        if read(at)==0x80000028 {entry=read(at+8);}
                        at+=read(at+4);
                    }
                    assert_eq!(at,32+read(20));
                    assert_eq!(entry,1024);
                    assert!(bytes.len()>=16392);
                }
                _ => assert_eq!(&bytes[18..20], &[183, 0]),
            }
            let host = match (std::env::consts::OS, std::env::consts::ARCH) {
                ("windows", "x86_64") => "windows-x64",
                ("linux", "aarch64") => "linux-arm64",
                ("linux", "x86_64") => "linux-x64",
                ("macos","aarch64")=>"macos-arm64",
                _ => "",
            };
            if host == target {
                let p = Command::new(out).output().unwrap();
                assert_eq!(p.status.code(), Some(i32::from(n >= 3)));
                let expected = match n {
                    0 => "66\n55\n60\n-9\n-12\n-9223372036854775808\n",
                    1 => "21\n720\n",
                    2 => "25\n10\n-9223372036854775808\n",
                    _ => "",
                };
                assert_eq!(p.stdout, expected.as_bytes());
            }
        }
    }
}

#[test]
fn mixed_values_trace_cycles_and_keep_live_roots() {
    let dir = tempfile::tempdir().unwrap();
    for target in ["windows-x64", "linux-x64", "linux-arm64", "macos-arm64"] {
        let out = dir.path().join(format!("{target}.exe"));
        let build = Command::new(env!("CARGO_BIN_EXE_nexa"))
            .args([
                "build",
                "examples/direct-heap.nx",
                "--direct",
                "--target",
                target,
                "--output",
            ])
            .arg(&out)
            .output()
            .unwrap();
        if target.ends_with("arm64") {
            assert!(!build.status.success());
            assert!(String::from_utf8_lossy(&build.stderr).contains("mixed values require x64"));
            assert!(!out.exists());
            continue;
        }
        assert!(
            build.status.success(),
            "{}",
            String::from_utf8_lossy(&build.stderr)
        );
        if std::env::consts::ARCH == "x86_64" && target.starts_with(std::env::consts::OS) {
            let p = Command::new(out).output().unwrap();
            assert!(p.status.success());
            assert_eq!(
                p.stdout,
                b"42\n2\n4\n1.5\n0.875\nhello Nexa\nbcd\ntrue\n2\n42\n7\ntrue\n"
            );
        }
    }
}
