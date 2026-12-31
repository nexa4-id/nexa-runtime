//! Portable VM application image. The footer stores the length and an integrity
//! checksum of the bundled UTF-8 source. This is not a signature or encryption.
use nexa_runtime::{compiler, Vm};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::{self, Read, Seek, SeekFrom, Write},
    path::Path,
};
const MAGIC: &[u8; 16] = b"NEXA-APP-018-END";
const JIT_MAGIC: &[u8; 16] = b"NEXA-JIT-023-END";
const FOOTER: u64 = 56;
const LIMIT: u64 = 64 * 1024 * 1024;
pub fn embedded() -> io::Result<Option<(String, bool)>> {
    let mut file = fs::File::open(env::current_exe()?)?;
    let size = file.metadata()?.len();
    if size < FOOTER {
        return Ok(None);
    }
    file.seek(SeekFrom::End(-(FOOTER as i64)))?;
    let mut tail = [0; FOOTER as usize];
    file.read_exact(&mut tail)?;
    let jit = &tail[40..] == JIT_MAGIC;
    if !jit && &tail[40..] != MAGIC {
        return Ok(None);
    }
    let len = u64::from_le_bytes(tail[..8].try_into().unwrap());
    let invalid = || {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid embedded Nexa application",
        )
    };
    if len > LIMIT || len > size - FOOTER {
        return Err(invalid());
    }
    file.seek(SeekFrom::Start(size - FOOTER - len))?;
    let mut src = vec![0; len as usize];
    file.read_exact(&mut src)?;
    if Sha256::digest(&src)[..] != tail[8..40] {
        return Err(invalid());
    }
    Ok(Some((String::from_utf8(src).map_err(|_| invalid())?, jit)))
}
pub fn build(source: &str, input: &Path, output: Option<&str>, jit: bool) -> Result<(), String> {
    if source.len() as u64 > LIMIT {
        return Err("application exceeds the 64 MiB source limit".into());
    }
    let path = match output {
        Some(name) => Path::new(name).to_owned(),
        None => input.with_extension(env::consts::EXE_EXTENSION),
    };
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let save = || -> io::Result<()> {
        let mut stage = tempfile::NamedTempFile::new_in(parent)?;
        let mut host = fs::File::open(env::current_exe()?)?;
        io::copy(&mut host, &mut stage)?;
        stage.write_all(source.as_bytes())?;
        stage.write_all(&(source.len() as u64).to_le_bytes())?;
        stage.write_all(&Sha256::digest(source.as_bytes()))?;
        stage.write_all(if jit { JIT_MAGIC } else { MAGIC })?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            stage
                .as_file()
                .set_permissions(fs::Permissions::from_mode(0o755))?;
        }
        stage.as_file().sync_all()?;
        stage.persist_noclobber(&path)?;
        Ok(())
    };
    save().map_err(|e| format!("{}: {e}", path.display()))?;
    println!("Built {}", path.display());
    Ok(())
}
pub fn execute(source: &str, jit: bool) -> Result<(), String> {
    let mut args = env::args().skip(1);
    let mut stats = false;
    let mut workers = 1;
    let mut data = "null".to_owned();
    while let Some(flag) = args.next() {
        if jit && flag == "--stats" {
            stats = true;
            continue;
        }
        let arg = args
            .next()
            .ok_or_else(|| format!("missing value for {flag}"))?;
        match flag.as_str() {
            "--workers" => {
                workers = arg
                    .parse()
                    .ok()
                    .filter(|n| (1..=256).contains(n))
                    .ok_or("invalid workers")?
            }
            "--input" => {
                data = fs::read_to_string(arg).map_err(|e| e.to_string())?;
                serde_json::from_str::<serde_json::Value>(&data).map_err(|e| e.to_string())?;
            }
            _ => return Err(format!("unknown application option {flag}")),
        }
    }
    let mut vm = if jit {
        Vm::with_jit(workers)
    } else {
        Vm::new(workers)
    }
    .map_err(|e| e.to_string())?;
    for line in vm.run_input(&compiler::compile(source)?, &data)? {
        println!("{line}");
    }
    if stats {
        eprintln!("native completed={}", vm.jit_stats().completed);
    }
    Ok(())
}
