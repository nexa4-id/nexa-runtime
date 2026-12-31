//! A kernel owns its RX allocation until all worker references are dropped.
use super::{Engine, Relaxed, Step, SLOTS};
use std::ffi::c_void;
#[cfg(target_arch = "x86_64")]
mod x64;
#[cfg(target_arch = "x86_64")]
use x64::Emitter;
#[cfg(any(target_arch = "aarch64", test))]
mod arm64;
#[cfg(target_arch = "aarch64")]
use arm64::Emitter;

#[cfg(windows)]
use windows_sys::Win32::System::{
    Diagnostics::Debug::FlushInstructionCache,
    Memory::{
        VirtualAlloc, VirtualFree, VirtualProtect, MEM_COMMIT, MEM_RELEASE, MEM_RESERVE,
        PAGE_EXECUTE_READ, PAGE_READWRITE,
    },
    Threading::GetCurrentProcess,
};

// The disk is not trusted to supply executable code. Rebuild a reference
// image and require byte-for-byte identity before reusing any cached image.
fn validated_image(engine: &Engine, generated: Vec<u8>) -> Vec<u8> {
    use sha2::{Digest, Sha256};
    use std::{
        fs,
        io::{Read, Write},
    };
    let Some(root) = &engine.disk else {
        return generated;
    };
    let dir = root.join(format!(
        "{}-{}-{}",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::ARCH,
        std::env::consts::OS
    ));
    if fs::create_dir_all(&dir).is_err() {
        engine.disk_rejects.fetch_add(1, Relaxed);
        return generated;
    }
    let key = Sha256::digest(&generated)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    let path = dir.join(format!("{key}.nxc"));
    if let Ok(meta) = fs::symlink_metadata(&path) {
        let mut data = Vec::new();
        if meta.is_file()
            && meta.len() == generated.len() as u64
            && fs::File::open(&path)
                .and_then(|f| f.take(meta.len() + 1).read_to_end(&mut data))
                .is_ok()
            && data == generated
        {
            engine.disk_hits.fetch_add(1, Relaxed);
            return data;
        }
        engine.disk_rejects.fetch_add(1, Relaxed);
        return generated;
    }
    let publish = || -> std::io::Result<()> {
        let mut staged = tempfile::NamedTempFile::new_in(&dir)?;
        staged.write_all(&generated)?;
        staged.persist_noclobber(&path)?;
        Ok(())
    };
    if publish().is_ok() {
        engine.disk_writes.fetch_add(1, Relaxed);
    } else {
        engine.disk_rejects.fetch_add(1, Relaxed);
    }
    generated
}

pub(super) struct Kernel(*mut c_void, usize);
// SAFETY: kernels are immutable after sealing. Each call borrows an exclusive
// scratch frame, and the mapping is kept alive by the owning Arc.
unsafe impl Send for Kernel {}
// SAFETY: no embedded mutable data or process-local addresses.
unsafe impl Sync for Kernel {}
impl Kernel {
    pub(super) fn compile(steps: &[Step], engine: &Engine) -> Option<Self> {
        let generated = Emitter::build(steps)?;
        if generated.is_empty() || generated.len() > 128 * 1024 {
            return None;
        }
        let code = validated_image(engine, generated);
        // SAFETY: the validated encoder only emits fixed leaf instruction
        // templates, internal branch offsets and bounded frame references.
        unsafe {
            #[cfg(windows)]
            let ptr = VirtualAlloc(
                std::ptr::null(),
                code.len(),
                MEM_COMMIT | MEM_RESERVE,
                PAGE_READWRITE,
            );
            #[cfg(target_os = "linux")]
            let ptr = {
                let p = libc::mmap(
                    std::ptr::null_mut(),
                    code.len(),
                    libc::PROT_READ | libc::PROT_WRITE,
                    libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
                    -1,
                    0,
                );
                if p == libc::MAP_FAILED {
                    return None;
                }
                p
            };
            if ptr.is_null() {
                return None;
            }
            let kernel = Kernel(ptr, code.len());
            std::ptr::copy_nonoverlapping(code.as_ptr(), ptr.cast(), code.len());
            #[cfg(windows)]
            {
                let mut old = 0;
                if VirtualProtect(ptr, kernel.1, PAGE_EXECUTE_READ, &mut old) == 0
                    || FlushInstructionCache(GetCurrentProcess(), ptr, kernel.1) == 0
                {
                    return None;
                }
            }
            #[cfg(target_os = "linux")]
            {
                if libc::mprotect(ptr, kernel.1, libc::PROT_READ | libc::PROT_EXEC) != 0 {
                    return None;
                }
                #[cfg(target_arch = "aarch64")]
                {
                    unsafe extern "C" {
                        fn __clear_cache(begin: *mut u8, end: *mut u8);
                    }
                    __clear_cache(ptr.cast(), ptr.cast::<u8>().add(kernel.1));
                }
            }
            Some(kernel)
        }
    }
    pub(super) fn execute(&self, frame: &mut [i64; SLOTS]) -> bool {
        // SAFETY: x64 templates accept RCX under Win64, ARM64 accepts X0
        // under AAPCS64. Both return status and preserve callee-saved registers.
        unsafe {
            #[cfg(target_arch = "x86_64")]
            let entry: unsafe extern "win64" fn(*mut i64) -> u32 = std::mem::transmute(self.0);
            #[cfg(target_arch = "aarch64")]
            let entry: unsafe extern "C" fn(*mut i64) -> u32 = std::mem::transmute(self.0);
            entry(frame.as_mut_ptr()) == 1
        }
    }
}
impl Drop for Kernel {
    fn drop(&mut self) {
        // SAFETY: a single owned mapping, released after all calls finish.
        unsafe {
            #[cfg(windows)]
            VirtualFree(self.0, 0, MEM_RELEASE);
            #[cfg(target_os = "linux")]
            libc::munmap(self.0, self.1);
        }
    }
}

#[cfg(target_arch = "x86_64")]
pub(super) fn object_image(
    steps: &[Step],
    constants: &[(usize, i64)],
    result: usize,
) -> Option<Vec<u8>> {
    Emitter::encode(steps, constants, Some(result))
}
