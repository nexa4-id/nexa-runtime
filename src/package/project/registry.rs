use super::{hash, read, save, Project};
use semver::{Version, VersionReq};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

#[cfg(test)]
mod tests;
mod web;
pub(super) use web::serve;
const LOCK: &str = "nexa.registry.lock";
const LIMIT: usize = 4 * 1024 * 1024;
type Deps = BTreeMap<String, String>;
type Catalog = Vec<Release>;
type Selection = BTreeMap<String, Release>;

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Release {
    name: String,
    version: String,
    description: String,
    requires: Deps,
    source: String,
    api: Vec<Api>,
}
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Eq)]
struct Api {
    signature: String,
    description: String,
}
fn document(source: &str) -> Result<Vec<Api>, String> {
    use crate::lexer::{lex, TokenKind as T};
    let tokens = lex(source)?;
    let chars = source.chars().collect::<Vec<_>>();
    let mut api = Vec::new();
    for (i, token) in tokens.iter().enumerate() {
        if !matches!(token.kind, T::Fn | T::Struct) {
            continue;
        }
        if token.kind == T::Fn && tokens.get(i + 1).is_some_and(|t| t.kind == T::LParen) {
            continue;
        }
        let end = tokens[i..]
            .iter()
            .find(|t| {
                if token.kind == T::Fn {
                    t.kind == T::RParen
                } else {
                    t.kind == T::RBrace
                }
            })
            .ok_or("incomplete declaration")?;
        let last = if token.kind == T::Fn {
            tokens[i..]
                .iter()
                .take_while(|t| !matches!(t.kind, T::LBrace | T::Eof))
                .last()
                .unwrap_or(end)
        } else {
            end
        };
        let mut last_offset = last.offset;
        if let T::Ident(name) = &last.kind {
            last_offset += name.chars().count() - 1;
        }
        let signature = chars[token.offset..=last_offset]
            .iter()
            .collect::<String>()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let prefix = chars[..token.offset]
            .iter()
            .rev()
            .take(4096)
            .copied()
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<String>();
        let mut lines = prefix
            .trim_end()
            .lines()
            .rev()
            .map_while(|line| line.trim().strip_prefix("///").map(str::trim))
            .collect::<Vec<_>>();
        lines.reverse();
        api.push(Api {
            signature,
            description: lines.join(" "),
        });
    }
    Ok(api)
}
pub(super) fn docs(root: &Path, p: &Project) -> Result<String, String> {
    let src = fs::read_to_string(root.join("lib.nx")).map_err(|e| e.to_string())?;
    let mut md = format!("# {} {}\n", p.name, p.version);
    for item in document(&src)? {
        md.push_str(&format!(
            "\n## `{}`\n\n{}\n",
            item.signature, item.description
        ));
    }
    Ok(md)
}
#[derive(Serialize, Deserialize, PartialEq)]
struct Snapshot {
    registry: String,
    requires: Deps,
    packages: Selection,
    checksums: Deps,
}
fn valid_name(name: &str) -> Result<(), String> {
    if name.len() > 64
        || !name.starts_with(|c: char| c.is_ascii_lowercase())
        || !name
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-' || c == b'_')
    {
        return Err(format!("invalid registry name {name}"));
    }
    Ok(())
}
fn requirement(s: &str) -> Result<VersionReq, String> {
    let raw = if Version::parse(s).is_ok() {
        format!("={s}")
    } else {
        s.to_owned()
    };
    VersionReq::parse(&raw).map_err(|e| format!("invalid range {s}: {e}"))
}
fn version(s: &str) -> Result<Version, String> {
    let v = Version::parse(s).map_err(|e| e.to_string())?;
    if !v.pre.is_empty() || !v.build.is_empty() {
        return Err("expected stable X.Y.Z version".into());
    }
    Ok(v)
}
impl Release {
    fn check(&self) -> Result<(), String> {
        valid_name(&self.name)?;
        version(&self.version)?;
        if self.source.len() > 128 * 1024
            || self.description.len() > 300
            || self.requires.len() > 64
        {
            return Err("package exceeds limits".into());
        }
        for (name, req) in &self.requires {
            valid_name(name)?;
            requirement(req)?;
        }
        Ok(())
    }
    fn digest(&self) -> String {
        hash(&serde_json::to_string(self).expect("serializable release"))
    }
}
// Try newest versions first. Backtrack when another path adds a conflicting constraint.
fn solve(index: &[Release], roots: &Deps) -> Result<Selection, String> {
    for (name, req) in roots {
        valid_name(name)?;
        requirement(req)?;
    }
    let mut candidates = BTreeMap::new();
    for r in index {
        r.check()?;
        let versions = candidates
            .entry(r.name.clone())
            .or_insert_with(BTreeMap::new);
        if versions.insert(version(&r.version)?, r).is_some() {
            return Err("duplicate package version".into());
        }
    }
    let mut chosen = Selection::new();
    if !search(&candidates, roots, &mut chosen, &mut 10000)? {
        return Err(format!(
            "no compatible versions, missing package or dependency cycle for {roots:?}"
        ));
    }
    Ok(chosen)
}
fn search(
    index: &BTreeMap<String, BTreeMap<Version, &Release>>,
    roots: &Deps,
    selected: &mut Selection,
    budget: &mut usize,
) -> Result<bool, String> {
    if *budget == 0 || selected.len() > 128 {
        return Err("dependency resolution limit".into());
    }
    *budget -= 1;
    let mut next = None;
    for (name, req) in roots
        .iter()
        .chain(selected.values().flat_map(|r| r.requires.iter()))
    {
        if let Some(r) = selected.get(name) {
            if !requirement(req)?.matches(&version(&r.version)?) {
                return Ok(false);
            }
        } else if next.is_none() {
            next = Some(name.clone());
        }
    }
    let Some(name) = next else {
        return Ok(order(selected, roots.keys()).is_ok());
    };
    let Some(versions) = index.get(&name) else {
        return Ok(false);
    };
    for r in versions.values().rev() {
        selected.insert(name.clone(), (*r).clone());
        if search(index, roots, selected, budget)? {
            return Ok(true);
        }
        selected.remove(&name);
    }
    Ok(false)
}
fn order<'a>(
    selected: &'a Selection,
    names: impl Iterator<Item = &'a String>,
) -> Result<Vec<&'a Release>, String> {
    fn visit<'a>(
        name: &str,
        s: &'a Selection,
        out: &mut Vec<&'a Release>,
        active: &mut BTreeSet<String>,
    ) -> Result<(), String> {
        if out.iter().any(|r| r.name == name) {
            return Ok(());
        }
        if active.len() >= 128 || !active.insert(name.into()) {
            return Err("dependency cycle or depth limit".into());
        }
        let r = s
            .get(name)
            .ok_or_else(|| format!("missing package {name}"))?;
        for dep in r.requires.keys() {
            visit(dep, s, out, active)?;
        }
        active.remove(name);
        out.push(r);
        Ok(())
    }
    let mut out = vec![];
    let mut active = BTreeSet::new();
    for n in names {
        visit(n, selected, &mut out, &mut active)?;
    }
    Ok(out)
}
fn validate(s: &Selection, roots: &Deps) -> Result<(), String> {
    let mut src = String::new();
    for r in order(s, roots.keys())? {
        src.push_str(&r.source);
        src.push('\n');
    }
    crate::compiler::compile(&format!("{src}\nfn main() {{}}")).map(|_| ())
}
fn accept(index: &mut Catalog, r: Release) -> Result<(), String> {
    r.check()?;
    if r.api != document(&r.source)? {
        return Err("API metadata differs from source".into());
    }
    let roots = Deps::from([(r.name.clone(), r.version.clone())]);
    index.push(r);
    let selected = solve(index, &roots)?;
    validate(&selected, &roots)?;
    if serde_json::to_vec(index).map_err(|e| e.to_string())?.len() > LIMIT {
        return Err("registry full".into());
    }
    Ok(())
}
fn snapshot(root: &Path, p: &Project) -> Result<Snapshot, String> {
    let s: Snapshot = read(&root.join(LOCK))?;
    if s.requires != p.requires || s.packages.len() != s.checksums.len() {
        return Err("registry lock differs from manifest".into());
    }
    for (name, r) in &s.packages {
        if name != &r.name || s.checksums.get(name) != Some(&r.digest()) {
            return Err("registry checksum mismatch".into());
        }
    }
    let exact = solve(
        &s.packages.values().cloned().collect::<Vec<_>>(),
        &p.requires,
    )?;
    if exact != s.packages {
        return Err("unexpected locked dependency".into());
    }
    Ok(s)
}
pub(super) fn tree(root: &Path, p: &Project) -> Result<String, String> {
    let mut lines: Vec<_> = p
        .dependencies
        .iter()
        .map(|(n, d)| format!("{n}@{} (local)", d.version))
        .collect();
    if !p.requires.is_empty() {
        let lock = snapshot(root, p)?;
        let mut visited = std::collections::BTreeSet::new();
        let mut stack: Vec<_> = lock.requires.keys().rev().map(|k| (k, 0)).collect();
        while let Some((name, depth)) = stack.pop() {
            let pkg = lock.packages.get(name).ok_or("missing dependency")?;
            let fresh = visited.insert(name);
            lines.push(format!(
                "{}{name}@{}{}",
                "  ".repeat(depth),
                pkg.version,
                if fresh { "" } else { " (shared)" }
            ));
            if fresh {
                stack.extend(pkg.requires.keys().rev().map(|k| (k, depth + 1)));
            }
        }
    }
    Ok(lines.join("\n"))
}
pub(super) fn resolve(
    root: &Path,
    p: &Project,
    id: &str,
    seen: &mut std::collections::HashSet<PathBuf>,
    out: &mut String,
) -> Result<(), String> {
    let s = snapshot(root, p)?;
    let key = p
        .requires
        .get_key_value(id)
        .ok_or("undeclared registry import")?
        .0;
    for r in order(&s.packages, std::iter::once(key))? {
        if seen.insert(root.join(".nexa").join(format!("{}.registry", r.digest()))) {
            out.push_str(&r.source);
            out.push('\n');
        }
    }
    Ok(())
}
pub(super) fn sync(root: &Path, p: &Project, mode: &str) -> Result<(), String> {
    let path = root.join(LOCK);
    if p.requires.is_empty() && !path.exists() {
        return Ok(());
    }
    if mode == "verify" || mode == "locked" {
        let s = snapshot(root, p)?;
        return validate(&s.packages, &p.requires);
    }
    if mode == "install" && path.exists() {
        let old: Snapshot = read(&path)?;
        if old.requires == p.requires {
            return snapshot(root, p).map(|_| ());
        }
    }
    let registry = if p.requires.is_empty() {
        String::new()
    } else {
        web::url()?
    };
    let index = if registry.is_empty() {
        vec![]
    } else {
        web::fetch(&registry)?
    };
    let packages = solve(&index, &p.requires)?;
    if packages.keys().any(|n| p.dependencies.contains_key(n)) {
        return Err("registry name conflicts with local package".into());
    }
    validate(&packages, &p.requires)?;
    let checksums = packages
        .iter()
        .map(|(n, r)| (n.clone(), r.digest()))
        .collect();
    save(
        &path,
        &Snapshot {
            registry,
            requires: p.requires.clone(),
            packages,
            checksums,
        },
    )
}
pub(super) fn edit(
    root: &Path,
    p: &mut Project,
    spec: &str,
    remove: bool,
) -> Result<String, String> {
    let (name, range) = spec.split_once('@').unwrap_or((spec, "*"));
    valid_name(name)?;
    requirement(range)?;
    let path = root.join(LOCK);
    let previous = if path.exists() {
        Some(snapshot(root, p)?)
    } else {
        None
    };
    if remove {
        p.requires.remove(name);
        let mut old = previous
            .as_ref()
            .ok_or("missing nexa.registry.lock")?
            .packages
            .clone();
        let retained = order(&old, p.requires.keys())?
            .into_iter()
            .map(|r| r.name.clone())
            .collect::<BTreeSet<_>>();
        old.retain(|name, _| retained.contains(name));
        let checksums = old.iter().map(|(n, r)| (n.clone(), r.digest())).collect();
        save(
            &path,
            &Snapshot {
                registry: previous.as_ref().unwrap().registry.clone(),
                requires: p.requires.clone(),
                packages: old,
                checksums,
            },
        )?;
    } else {
        p.requires.insert(name.into(), range.into());
        sync(root, p, "update")?;
    }
    if let Err(e) = save(&root.join(super::MANIFEST), p) {
        if let Some(old) = previous {
            save(&path, &old)?;
        } else {
            fs::remove_file(path).map_err(|err| err.to_string())?;
        }
        return Err(e);
    }
    Ok(format!(
        "{} {name}",
        if remove { "removed" } else { "installed" }
    ))
}
pub(super) fn publish(
    root: &Path,
    p: &Project,
    dry: bool,
    catalog: Option<&Path>,
) -> Result<String, String> {
    if !p.dependencies.is_empty() {
        return Err("publish requires registry dependencies only".into());
    }
    let source = fs::read_to_string(root.join("lib.nx"))
        .map_err(|e| format!("lib.nx: {e}"))?
        .replace("\r\n", "\n");
    let release = Release {
        api: document(&source)?,
        name: p.name.clone(),
        version: p.version.clone(),
        description: p.description.clone(),
        requires: p.requires.clone(),
        source,
    };
    release.check()?;
    let info = format!(
        "{}@{} sha256 {}",
        release.name,
        release.version,
        release.digest()
    );
    if let Some(path) = catalog {
        if path.is_symlink() || path.file_name().is_none_or(|n| n != "index.json") {
            return Err("expected a regular catalog index.json".into());
        }
        let mut index: Catalog = read(path)?;
        accept(&mut index, release)?;
        let mut bytes = serde_json::to_vec_pretty(&index).map_err(|e| e.to_string())?;
        bytes.push(b'\n');
        if bytes.len() > LIMIT {
            return Err("registry full".into());
        }
        save(path, &index)?;
        return Ok(format!("staged {info} in {} for review", path.display()));
    }
    if dry {
        let mut index = if p.requires.is_empty() {
            vec![]
        } else {
            web::fetch(&web::url()?)?
        };
        accept(&mut index, release)?;
        return Ok(format!("dry run: {info}"));
    }
    web::upload(&web::url()?, &release)?;
    Ok(format!("published {info}"))
}
