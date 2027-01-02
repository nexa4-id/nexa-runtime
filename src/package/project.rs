use serde::{de::DeserializeOwned, Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
};

const MANIFEST: &str = "nexa.json";
const LOCK: &str = "nexa.lock";
mod registry;

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Dependency {
    version: String,
    path: PathBuf,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Project {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    description: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    requires: BTreeMap<String, String>,
    name: String,
    version: String,
    dependencies: BTreeMap<String, Dependency>,
}
#[derive(Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Pin {
    source: Dependency,
    sha256: String,
}
type Lock = BTreeMap<String, Pin>;

fn read<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}
fn save(path: &Path, data: &impl Serialize) -> Result<(), String> {
    let mut bytes = serde_json::to_vec_pretty(data).map_err(|e| e.to_string())?;
    bytes.push(b'\n');
    if fs::read(path).is_ok_and(|s| s == bytes) {
        return Ok(());
    }
    let mut file = tempfile::NamedTempFile::new_in(path.parent().unwrap_or(Path::new(".")))
        .map_err(|e| e.to_string())?;
    file.write_all(&bytes).map_err(|e| e.to_string())?;
    file.persist(path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(())
}
fn project(root: &Path) -> Result<Project, String> {
    let p: Project = read(&root.join(MANIFEST))?;
    super::parse_id(&format!("{}@{}", p.name, p.version))?;
    for (name, d) in &p.dependencies {
        super::parse_id(&format!("{name}@{}", d.version))?;
        if d.path.extension().and_then(|s| s.to_str()) != Some("nx") {
            return Err(format!("{name}: expected .nx source"));
        }
    }
    Ok(p)
}
pub(super) fn hash(source: &str) -> String {
    use std::fmt::Write;
    let mut hex = String::with_capacity(64);
    for byte in Sha256::digest(source.as_bytes()) {
        write!(&mut hex, "{byte:02x}").expect("writing to a String is infallible");
    }
    hex
}
fn cached(root: &Path, digest: &str) -> Result<PathBuf, String> {
    if digest.len() != 64 || !digest.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("invalid SHA-256 in nexa.lock".into());
    }
    let dir = root.join(".nexa");
    if dir.is_symlink() {
        return Err("expected a local .nexa directory".into());
    }
    Ok(dir.join(format!("{digest}.nx")))
}
fn verified(root: &Path, pin: &Pin) -> Result<(PathBuf, String), String> {
    let path = cached(root, &pin.sha256)?;
    let src =
        fs::read_to_string(&path).map_err(|_| "missing package, run nexa install --locked")?;
    if hash(&src) != pin.sha256 {
        return Err("package checksum mismatch".into());
    }
    Ok((path, src))
}
pub(super) fn resolve(
    root: &Path,
    name: &str,
    seen: &mut std::collections::HashSet<PathBuf>,
    out: &mut String,
) -> Result<(), String> {
    let p = project(root)?;
    if p.requires.contains_key(name) {
        return registry::resolve(root, &p, name, seen, out);
    }
    let dep = p
        .dependencies
        .get(name)
        .ok_or_else(|| format!("undeclared package '{name}'"))?;
    let lock: Lock = read(&root.join(LOCK))?;
    let pin = lock
        .get(name)
        .filter(|rec| rec.source == *dep)
        .ok_or("stale lock, run nexa install")?;
    let (path, source) = verified(root, pin)?;
    if seen.insert(path) {
        out.push_str(&source);
        out.push('\n');
    }
    Ok(())
}

pub(super) fn write_new(path: &Path, content: &str) -> Result<(), String> {
    fs::File::create_new(path)
        .and_then(|mut file| file.write_all(content.as_bytes()))
        .map_err(|e| format!("{}: {e}", path.display()))
}

pub(super) fn init(dir: &Path, entry: &str, source: &str) -> Result<String, String> {
    if !dir.exists() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let dir = dir.canonicalize().map_err(|e| e.to_string())?;
    for name in [MANIFEST, LOCK, entry] {
        let path = dir.join(name);
        if path.exists() || path.is_symlink() {
            return Err(format!("refusing to overwrite {name}"));
        }
    }
    let name = dir
        .file_name()
        .and_then(|s| s.to_str())
        .filter(|s| super::parse_id(&format!("{s}@0.1.0")).is_ok())
        .unwrap_or("app");
    let p = Project {
        description: String::new(),
        requires: BTreeMap::new(),
        name: name.into(),
        version: "0.1.0".into(),
        dependencies: BTreeMap::new(),
    };
    write_new(&dir.join(entry), source)?;
    save(&dir.join(MANIFEST), &p)?;
    save(&dir.join(LOCK), &Lock::new())?;
    let ignore = dir.join(".gitignore");
    if !ignore.exists() && !ignore.is_symlink() {
        fs::File::create_new(ignore)
            .and_then(|mut f| f.write_all(b".nexa/\n"))
            .map_err(|e| e.to_string())?;
    }
    Ok(format!("created {name}"))
}

fn prepare(root: &Path, dep: &Dependency) -> Result<(Pin, String), String> {
    let src = super::bundle_mode(&root.join(&dep.path), false)?;
    crate::compiler::compile(&format!("{src}\nfn main() {{}}"))?;
    Ok((
        Pin {
            source: dep.clone(),
            sha256: hash(&src),
        },
        src,
    ))
}
fn cache(root: &Path, pin: &Pin, src: &str) -> Result<(), String> {
    let path = cached(root, &pin.sha256)?;
    if path.exists() {
        return verified(root, pin).map(|_| ());
    }
    let dir = root.join(".nexa");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let mut file = tempfile::NamedTempFile::new_in(dir).map_err(|e| e.to_string())?;
    file.write_all(src.as_bytes()).map_err(|e| e.to_string())?;
    file.persist_noclobber(&path).map_err(|e| e.to_string())?;
    Ok(())
}
pub fn command(cmd: &str, args: &[String]) -> Result<String, String> {
    if cmd == "learn"
        && matches!(
            args.first().map(String::as_str),
            Some("start" | "check" | "lesson" | "progress")
        )
    {
        return super::academy::command(args);
    }
    if matches!(cmd, "new" | "learn") {
        return super::templates::command(cmd, args);
    }
    if cmd == "registry" {
        return registry::serve(args);
    }
    let root = std::env::current_dir().map_err(|e| e.to_string())?;
    if cmd == "init" {
        let library = args.first().is_some_and(|s| s == "--lib");
        let rest = &args[usize::from(library)..];
        if rest.len() > 1 {
            return Err("init [--lib] [DIRECTORY]".into());
        }
        let (entry, source) = if library {
            (
                "lib.nx",
                "/// Return the input unchanged.\nfn identity(value) { return value; }\n",
            )
        } else {
            ("main.nx", super::templates::HELLO)
        };
        return init(
            &root.join(rest.first().map_or(".", String::as_str)),
            entry,
            source,
        );
    }
    if let ("install", [module, id]) = (cmd, args) {
        super::install(Path::new(module), id)?;
        return Ok(format!("installed packages/{id}.nx"));
    }
    let mut p = project(&root)?;
    if cmd == "doc" && args.is_empty() {
        return registry::docs(&root, &p);
    }
    if cmd == "publish" {
        if let [flag, path] = args {
            if flag == "--catalog" {
                return registry::publish(&root, &p, false, Some(Path::new(path)));
            }
        }
        if !args.is_empty() && args != ["--dry-run"] {
            return Err("publish [--dry-run | --catalog INDEX_JSON]".into());
        }
        return registry::publish(&root, &p, !args.is_empty(), None);
    }
    if let [name] = args {
        if cmd == "install" && !name.starts_with('-') {
            return registry::edit(&root, &mut p, name, false);
        }
        if cmd == "remove" && p.requires.contains_key(name) {
            return registry::edit(&root, &mut p, name, true);
        }
    }
    let lock_path = root.join(LOCK);
    let mut lock: Lock = if lock_path.exists() {
        read(&lock_path)?
    } else if cmd == "install" && args.is_empty() {
        Lock::new()
    } else {
        return Err("missing nexa.lock, run nexa install".into());
    };
    match (cmd, args) {
        ("tree", []) => return registry::tree(&root, &p),
        ("list", []) => {
            return Ok(p
                .dependencies
                .iter()
                .map(|(n, d)| format!("{n}@{}  {}", d.version, d.path.display()))
                .chain(p.requires.iter().map(|(n, r)| format!("{n}@{r}  registry")))
                .collect::<Vec<_>>()
                .join("\n"))
        }
        ("add", [id, path]) => {
            let (name, version) = super::parse_id(id)?;
            if p.dependencies.contains_key(name) || p.requires.contains_key(name) {
                return Err("package already declared, remove it first".into());
            }
            if !path.ends_with(".nx") {
                return Err("expected .nx source".into());
            }
            let dep = Dependency {
                version: version.into(),
                path: path.replace(std::path::MAIN_SEPARATOR, "/").into(),
            };
            let (pin, src) = prepare(&root, &dep)?;
            cache(&root, &pin, &src)?;
            lock.insert(name.into(), pin);
            p.dependencies.insert(name.into(), dep);
        }
        ("remove", [name]) => {
            if p.dependencies.remove(name).is_none() {
                return Err("unknown package".into());
            }
            lock.remove(name);
        }
        ("install", []) | ("install", [_]) | ("update", []) => {
            let locked = !args.is_empty();
            if locked && args[0] != "--locked" {
                return Err("expected --locked".into());
            }
            let mut next = Lock::new();
            let mut sources = BTreeMap::new();
            for (name, dep) in &p.dependencies {
                let (pin, src) = prepare(&root, dep).map_err(|e| format!("{name}: {e}"))?;
                if cmd != "update"
                    && lock
                        .get(name)
                        .is_some_and(|old| old.source == *dep && *old != pin)
                {
                    return Err(format!(
                        "{name}: source changed, review it before nexa update"
                    ));
                }
                next.insert(name.clone(), pin);
                sources.insert(name, src);
            }
            if locked && lock != next {
                return Err("manifest and lock differ".into());
            }
            registry::sync(&root, &p, if locked { "locked" } else { cmd })?;
            for (name, src) in sources {
                cache(&root, &next[name], &src)?;
            }
            if !locked {
                save(&lock_path, &next)?;
            }
            return Ok(format!(
                "installed {} direct package(s)",
                next.len() + p.requires.len()
            ));
        }
        ("verify", []) => {
            registry::sync(&root, &p, "verify")?;
            if p.dependencies.len() != lock.len() {
                return Err("manifest and lock differ".into());
            }
            for (name, d) in &p.dependencies {
                let pin = lock
                    .get(name)
                    .filter(|pin| pin.source == *d)
                    .ok_or("manifest and lock differ")?;
                verified(&root, pin)?;
            }
            return Ok(format!(
                "verified {} direct package(s)",
                lock.len() + p.requires.len()
            ));
        }
        _ => return Err("invalid arguments, see nexa help".into()),
    }
    let previous: Lock = read(&lock_path)?;
    save(&lock_path, &lock)?;
    if let Err(err) = save(&root.join(MANIFEST), &p) {
        save(&lock_path, &previous)
            .map_err(|rollback| format!("{err}, lock rollback failed: {rollback}"))?;
        return Err(err);
    }
    Ok(format!("{cmd}: {}", args[0]))
}
