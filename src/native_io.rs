//! Optional device and database clients, resolved only in an explicit CLI invocation.
use serde_json::Value;
use std::{
    ffi::{c_char, c_void, CString},
    io::Read,
    ptr::null_mut,
};
mod db;
mod gpu;
type Ptr = *mut c_void;
type Str = *const c_char;

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryExW(name: *const u16, file: Ptr, flags: u32) -> Ptr;
    fn GetProcAddress(lib: Ptr, name: Str) -> Ptr;
}
// Keep loaded modules alive until the CLI process exits.
struct Library(Ptr);
impl Library {
    fn open(key: &str, unix: &str, mac: &str, windows: &str) -> Result<Self, String> {
        let default = if cfg!(windows) {
            windows
        } else if cfg!(target_os = "macos") {
            mac
        } else {
            unix
        };
        let name = match std::env::var(key) {
            Ok(path) if std::path::Path::new(&path).is_absolute() => path,
            Ok(_) => return Err(format!("{key} must be an absolute library path")),
            Err(_) => default.to_owned(),
        };
        #[cfg(windows)]
        let handle = unsafe {
            let wide: Vec<u16> = name.encode_utf16().chain([0]).collect();
            // System32 plus the explicit DLL directory when an absolute path is provided.
            LoadLibraryExW(
                wide.as_ptr(),
                null_mut(),
                if name == default { 0x800 } else { 0x900 },
            )
        };
        #[cfg(unix)]
        let handle = unsafe {
            libc::dlopen(
                CString::new(name).unwrap().as_ptr(),
                libc::RTLD_NOW | libc::RTLD_LOCAL,
            )
        };
        if handle.is_null() {
            return Err(format!(
                "Cannot load {default}. Set {key} to the installed library's absolute path."
            ));
        }
        Ok(Self(handle))
    }
    unsafe fn sym(&self, name: &str) -> Result<Ptr, String> {
        let c = CString::new(name).unwrap();
        #[cfg(windows)]
        let p = GetProcAddress(self.0, c.as_ptr());
        #[cfg(unix)]
        let p = libc::dlsym(self.0, c.as_ptr());
        if p.is_null() {
            Err(format!("Missing client symbol {name}"))
        } else {
            Ok(p)
        }
    }
}
// Every call site specifies the vendor ABI. Supported targets are 64-bit only.
macro_rules! api {
    ($lib:ident,$name:ident,$ty:ty) => {
        std::mem::transmute::<Ptr, $ty>($lib.sym(stringify!($name))?)
    };
}
use api;
pub fn run(cmd: &str, args: Vec<String>) -> Result<(), String> {
    if cmd == "db-pool" {
        return db::pool(&args);
    }
    let [engine] = args.as_slice() else {
        return Err("expected one backend".into());
    };
    let max = if cmd == "gpu" { 16777216 } else { 65536 };
    let mut buf = Vec::new();
    std::io::stdin()
        .take(max + 1)
        .read_to_end(&mut buf)
        .map_err(|e| e.to_string())?;
    if buf.len() as u64 > max {
        return Err("input limit exceeded".into());
    }
    let input: Value = serde_json::from_slice(&buf).map_err(|e| e.to_string())?;
    let output = if cmd == "gpu" {
        gpu::run(engine, &input)?
    } else {
        db::run(engine, &input)?
    };
    println!("{output}");
    Ok(())
}
