#![cfg(all(nexa_native, target_arch = "x86_64"))]
use nexa_runtime::{compiler, vm};
#[test]
fn exported_kernel_is_a_coff_leaf() {
    let program = compiler::compile(include_str!("../examples/machine.nx")).unwrap();
    let image = vm::coff(&program).unwrap();
    assert_eq!(&image[..4], &[0x64, 0x86, 1, 0]);
    assert!(image.ends_with(&[4, 0, 0, 0]));
    assert!(
        vm::coff(&compiler::compile("fn kernel(x){print(x);return x;}fn main(){}").unwrap())
            .is_err()
    );
}
#[cfg(windows)]
#[test]
fn windows_link_and_call() {
    use std::{fs, process::Command};
    let dir = tempfile::tempdir().unwrap();
    let src = dir.path().join("sample.nx");
    fs::write(&src, include_str!("../examples/machine.nx")).unwrap();
    assert!(Command::new(env!("CARGO_BIN_EXE_nexa"))
        .current_dir(dir.path())
        .args(["build", "sample.nx", "--object", "--output", "kernel.obj"])
        .status()
        .unwrap()
        .success());
    fs::write(
        dir.path().join("host.rs"),
        r#"
    extern "system" { fn nexa_fn(frame:*mut i64)->u32; }
    fn main() {
        let mut frame=[0i64;32];
        frame[0]=7; frame[1]=9;
        unsafe {assert_eq!(nexa_fn(frame.as_mut_ptr()),1);}
        assert_eq!(frame[0],42);
        frame[0]=i64::MAX;frame[1]=1;
        unsafe {assert_eq!(nexa_fn(frame.as_mut_ptr()),0);}
    }"#,
    )
    .unwrap();
    assert!(Command::new("rustc")
        .current_dir(dir.path())
        .args(["host.rs", "-C", "link-arg=kernel.obj", "-o", "host.exe"])
        .status()
        .unwrap()
        .success());
    assert!(Command::new(dir.path().join("host.exe"))
        .status()
        .unwrap()
        .success());
}
