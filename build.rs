fn main() {
    println!("cargo:rustc-check-cfg=cfg(nexa_native)");
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap();
    let arch = std::env::var("CARGO_CFG_TARGET_ARCH").unwrap();
    let endian = std::env::var("CARGO_CFG_TARGET_ENDIAN").unwrap();
    if endian == "little"
        && matches!(
            (os.as_str(), arch.as_str()),
            ("linux", "aarch64" | "x86_64") | ("windows", "x86_64")
        )
    {
        println!("cargo:rustc-cfg=nexa_native");
    }
}
