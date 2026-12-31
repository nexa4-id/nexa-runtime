use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};
mod academy;
mod project;
mod templates;
pub use project::command;
pub fn bundle(path: &Path) -> Result<String, String> {
    bundle_mode(path, true)
}
fn bundle_mode(path: &Path, allow_packages: bool) -> Result<String, String> {
    let path = path.canonicalize().map_err(|e| e.to_string())?;
    let mut out = String::new();
    load(
        &path,
        path.parent().ok_or("missing parent")?,
        &mut Vec::new(),
        &mut HashSet::new(),
        &mut out,
        allow_packages,
    )?;
    Ok(out)
}
fn load(
    path: &Path,
    root: &Path,
    stack: &mut Vec<PathBuf>,
    seen: &mut HashSet<PathBuf>,
    out: &mut String,
    allow_packages: bool,
) -> Result<(), String> {
    if !path.starts_with(root) {
        return Err("import outside package".into());
    }
    if stack.len() >= 64 || stack.iter().any(|p| p == path) {
        return Err("cyclic or deep import".into());
    }
    if !seen.insert(path.into()) {
        return Ok(());
    }
    stack.push(path.into());
    let source = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut header = true;
    for line in source.lines() {
        let text = line.trim();
        if header {
            if let Some(name) = text
                .strip_prefix("import \"")
                .and_then(|v| v.strip_suffix("\";"))
            {
                if let Some(id) = name.strip_prefix("pkg:") {
                    if !allow_packages {
                        return Err("a library must bundle its own relative imports".into());
                    }
                    project::resolve(root, id, seen, out)?;
                    continue;
                }
                if !name.ends_with(".nx") {
                    return Err("expected .nx import".into());
                }
                let target = path
                    .parent()
                    .ok_or("missing parent")?
                    .join(name)
                    .canonicalize()
                    .map_err(|e| format!("{name}: {e}"))?;
                load(&target, root, stack, seen, out, allow_packages)?;
                continue;
            }
            if !text.is_empty() && !text.starts_with("//") {
                header = false;
            }
        }
        out.push_str(line);
        out.push('\n');
    }
    stack.pop();
    Ok(())
}

fn parse_id(id: &str) -> Result<(&str, &str), String> {
    let (name, version) = id.split_once('@').ok_or("expected NAME@VERSION")?;
    if name.is_empty()
        || !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        || version.split('.').count() != 3
        || !version.split('.').all(|s| {
            !s.is_empty() && s.chars().all(|c| c.is_ascii_digit()) && s.parse::<u32>().is_ok()
        })
    {
        return Err("expected package name and version like model@1.0.0".into());
    }
    Ok((name, version))
}
pub fn install(module: &Path, id: &str) -> Result<(), String> {
    use std::io::Write;
    parse_id(id)?;
    let src = bundle_mode(module, false)?;
    crate::compiler::compile(&format!("{src}\nfn main() {{}}"))?;
    fs::create_dir_all("packages").map_err(|e| e.to_string())?;
    fs::File::create_new(Path::new("packages").join(format!("{id}.nx")))
        .and_then(|mut f| f.write_all(src.as_bytes()))
        .map_err(|e| e.to_string())
}
