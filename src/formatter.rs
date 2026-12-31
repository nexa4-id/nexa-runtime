use nexa_runtime::lexer::{lex, TokenKind};
use std::{fs, io::Write, path::Path};

// Only whitespace changes are allowed. Keep strings and comments opaque.
pub fn format(source: &str) -> Result<String, String> {
    let original = lex(source)?;
    let mut depth = 0usize;
    let mut output = String::new();
    let mut quote = false;
    for line in source.lines() {
        let inside = quote;
        let mut escape = false;
        let mut indent = depth;
        let mut leading = true;
        let mut chars = line.chars().peekable();
        while let Some(c) = chars.next() {
            if quote {
                if escape {
                    escape = false;
                } else if c == '\\' {
                    escape = true;
                } else if c == '"' {
                    quote = false;
                }
                continue;
            }
            if c == '/' && chars.peek() == Some(&'/') {
                break;
            }
            if c == '"' {
                quote = true;
            }
            if c == '{' {
                depth += 1;
            }
            if c == '}' {
                depth = depth.checked_sub(1).ok_or("unmatched closing brace")?;
                if leading {
                    indent = depth;
                }
            } else if !c.is_whitespace() {
                leading = false;
            }
        }
        if !inside && !line.trim().is_empty() {
            output += &"    ".repeat(indent);
        }
        let clean = if inside { line } else { line.trim_start() };
        output += if quote { clean } else { clean.trim_end() };
        output.push('\n');
    }
    if depth != 0 {
        return Err("unclosed brace".into());
    }
    let after = lex(&output)?;
    if original
        .iter()
        .map(|t| &t.kind)
        .ne(after.iter().map(|t| &t.kind))
    {
        return Err("formatting would change tokens".into());
    }
    if original
        .iter()
        .any(|t| matches!(&t.kind,TokenKind::Text(s) if s.contains("\r\n")))
        && source.contains("\r\n")
    {
        return Err("multiline string with CRLF requires manual formatting".into());
    }
    Ok(output)
}
pub fn command(args: Vec<String>) -> Result<(), String> {
    let mut file = None;
    let mut check = false;
    for a in args {
        if a == "--check" {
            check = true;
        } else if a.starts_with("--") || file.is_some() {
            return Err("usage: nexa fmt [FILE] [--check]".into());
        } else {
            file = Some(a);
        }
    }
    let path = Path::new(file.as_deref().unwrap_or("main.nx"));
    let meta = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if !meta.is_file() {
        return Err("expected a regular source file".into());
    }
    let input = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let output = format(&input)?;
    if output == input {
        return Ok(());
    }
    if check {
        return Err(format!("{} needs formatting", path.display()));
    }
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut stage = tempfile::NamedTempFile::new_in(parent).map_err(|e| e.to_string())?;
    stage
        .write_all(output.as_bytes())
        .map_err(|e| e.to_string())?;
    stage
        .as_file()
        .set_permissions(meta.permissions())
        .map_err(|e| e.to_string())?;
    stage.persist(path).map_err(|e| e.to_string())?;
    Ok(())
}
