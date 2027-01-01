//! JSON-RPC over stdio. Diagnostics only compile the current buffer.
//! Editor input is never run or used to launch external commands.
use nexa_runtime::{compiler, standard_functions};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    io::{self, BufRead, Write},
};

fn position(text: &str, offset: usize) -> Value {
    let (mut line, mut col) = (0, 0);
    for c in text.chars().take(offset) {
        if c == '\n' {
            line += 1;
            col = 0;
        } else {
            col += c.len_utf16();
        }
    }
    json!({"line":line,"character":col})
}
fn diagnostic(text: &str) -> Vec<Value> {
    // Avoid misleading missing-symbol errors for imports not loaded in memory.
    let result = if text.lines().any(|s| s.trim_start().starts_with("import ")) {
        nexa_runtime::lexer::lex(text).map(|_| ())
    } else {
        match compiler::compile(text) {
            Err(e) if e == "missing fn main()" => {
                compiler::compile(&format!("{text}\nfn main(){{}}")).map(|_| ())
            }
            r => r.map(|_| ()),
        }
    };
    match result {
        Ok(()) => vec![],
        Err(message) => {
            let offset = message
                .rsplit_once("offset ")
                .and_then(|(_, n)| n.split_whitespace().next()?.parse::<usize>().ok())
                .unwrap_or(0);
            let width = if message.contains("unknown variable") {
                text.chars()
                    .skip(offset)
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .count()
                    .max(1)
            } else {
                1
            };
            vec![
                json!({"range":{"start":position(text,offset),"end":position(text,offset.saturating_add(width))},"message":message,"severity":1,"source":"Nexa"}),
            ]
        }
    }
}
fn cursor(text: &str, pos: &Value) -> usize {
    let target = pos["line"].as_u64().unwrap_or_default();
    let column = pos["character"].as_u64().unwrap_or_default();
    let (mut line, mut col) = (0, 0);
    text.chars()
        .take_while(|&c| {
            if line == target && (col >= column || c == '\n') {
                return false;
            }
            if c == '\n' {
                line += 1;
                col = 0;
            } else {
                col += c.len_utf16() as u64;
            }
            true
        })
        .count()
}

fn symbols(text: &str, pos: &Value) -> Vec<Value> {
    use nexa_runtime::lexer::{lex, TokenKind as K};
    let end = cursor(text, pos);
    let tokens = lex(text)
        .or_else(|_| lex(&text.chars().take(end).collect::<String>()))
        .unwrap_or_default();
    let mut scopes = vec![Vec::<String>::new()];
    let mut found = std::collections::BTreeMap::new();
    let mut params = Vec::new();
    let mut signature = false;
    let mut in_params = false;
    let mut expect_param = false;
    for (i, token) in tokens.iter().enumerate() {
        let next = tokens.get(i + 1).map(|t| &t.kind);
        if token.kind == K::Fn {
            if let Some(K::Ident(name)) = next {
                found.insert(
                    name.clone(),
                    json!({"label":name,"kind":3,"detail":format!("fn {name}")}),
                );
            }
        }
        if token.offset >= end {
            continue;
        }
        match &token.kind {
            K::Fn => {
                signature = true;
                params.clear();
            }
            K::LParen if signature => {
                in_params = true;
                expect_param = true;
            }
            K::Comma if in_params => expect_param = true,
            K::Ident(name) if in_params && expect_param => {
                params.push(name.clone());
                expect_param = false;
            }
            K::RParen => in_params = false,
            K::LBrace => {
                scopes.push(std::mem::take(&mut params));
                signature = false;
            }
            K::RBrace if scopes.len() > 1 => {
                scopes.pop();
            }
            K::Let => {
                if let Some(K::Ident(name)) = next {
                    if tokens[i + 1].offset + name.chars().count() <= end {
                        scopes.last_mut().unwrap().push(name.clone());
                    }
                }
            }
            _ => {}
        }
    }
    for name in scopes.into_iter().flatten() {
        found.insert(
            name.clone(),
            json!({"label":name,"kind":6,"detail":"local"}),
        );
    }
    found.into_values().collect()
}

fn completions(doc: Option<&String>, pos: &Value) -> Value {
    let mut items: Vec<_> = standard_functions()
        .iter()
        .map(|(name, n)| json!({"label":name,"kind":3,"detail":format!("{n} arguments")}))
        .collect();
    for k in [
        "let",
        "fn",
        "return",
        "while",
        "if",
        "else",
        "print",
        "struct",
        "enum",
        "match",
        "async",
        "await",
        "class",
        "interface",
        "extends",
        "implements",
        "worker.submit",
        "worker.wait",
        "try",
        "break",
        "continue",
    ] {
        items.push(json!({"label":k,"kind":14}));
    }
    if let Some(text) = doc {
        items.extend(symbols(text, pos));
    }
    Value::Array(items)
}
fn send(out: &mut impl Write, msg: Value) -> Result<(), String> {
    let bytes = serde_json::to_vec(&msg).map_err(|e| e.to_string())?;
    write!(out, "Content-Length: {}\r\n\r\n", bytes.len())
        .and_then(|_| out.write_all(&bytes))
        .and_then(|_| out.flush())
        .map_err(|e| e.to_string())
}
pub fn serve() -> Result<(), String> {
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    let mut docs = HashMap::<String, String>::new();
    let mut stopped = false;
    loop {
        let mut size = None;
        loop {
            let mut header = String::new();
            if input.read_line(&mut header).map_err(|e| e.to_string())? == 0 {
                return Ok(());
            }
            if header.trim().is_empty() {
                break;
            }
            if let Some((k, v)) = header.split_once(':') {
                if k.eq_ignore_ascii_case("Content-Length") {
                    size = v.trim().parse::<usize>().ok();
                }
            }
        }
        let mut bytes = vec![
            0;
            size.filter(|v| *v <= 8 * 1024 * 1024)
                .ok_or("invalid LSP content length")?
        ];
        io::Read::read_exact(&mut input, &mut bytes).map_err(|e| e.to_string())?;
        let msg: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        let method = msg["method"].as_str().unwrap_or_default();
        let params = &msg["params"];
        let doc = &params["textDocument"];
        let uri = doc["uri"].as_str().unwrap_or_default();
        let id = &msg["id"];
        let result = match method {
            "exit" => {
                return if stopped {
                    Ok(())
                } else {
                    Err("exit before shutdown".into())
                }
            }
            "initialize" => {
                json!({"capabilities":{"textDocumentSync":1,"completionProvider":{},"documentFormattingProvider":true},"serverInfo":{"name":"Nexa","version":env!("CARGO_PKG_VERSION")}})
            }
            "shutdown" => {
                stopped = true;
                Value::Null
            }
            "textDocument/didClose" | "textDocument/didOpen" | "textDocument/didChange" => {
                let errors = if method == "textDocument/didClose" {
                    docs.remove(uri);
                    vec![]
                } else {
                    let text = if method == "textDocument/didOpen" {
                        doc["text"].as_str()
                    } else {
                        params["contentChanges"]
                            .as_array()
                            .and_then(|v| v.last())
                            .and_then(|c| c["text"].as_str())
                    };
                    let Some(text) = text else {
                        continue;
                    };
                    docs.insert(uri.into(), text.into());
                    diagnostic(text)
                };
                send(
                    &mut output,
                    json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":uri,"version":doc["version"],"diagnostics":errors}}),
                )?;
                continue;
            }
            "textDocument/completion" => completions(docs.get(uri), &params["position"]),
            "textDocument/formatting" => {
                let Some(text) = docs.get(uri) else {
                    send(&mut output, json!({"jsonrpc":"2.0","id":id,"result":[]}))?;
                    continue;
                };
                match crate::formatter::format(text) {
                    Ok(next) if next != *text => {
                        json!([{"range":{"start":position(text,0),"end":position(text,usize::MAX)},"newText":next}])
                    }
                    _ => json!([]),
                }
            }
            _ => {
                if !id.is_null() {
                    send(
                        &mut output,
                        json!({"jsonrpc":"2.0","id":id,"error":{"code":-32601,"message":"Method not found"}}),
                    )?;
                }
                continue;
            }
        };
        if !id.is_null() {
            send(
                &mut output,
                json!({"jsonrpc":"2.0","id":id,"result":result}),
            )?;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scoped_completions_and_unicode_errors() {
        let text = "fn demo(arg: int) { let outer=arg; if (arg) { let inner=2; } print(arg); }\nfn main(){let other=2;}";
        let list = symbols(text, &json!({"line":0,"character":65}));
        for label in ["arg", "outer", "demo", "main"] {
            assert!(list.iter().any(|x| x["label"] == label), "{list:?}");
        }
        for label in ["inner", "other"] {
            assert!(!list.iter().any(|x| x["label"] == label));
        }
        let bad = "fn main(){\nprint(\"😀\"); print(missing);\n}";
        let errors = diagnostic(bad);
        assert_eq!(
            errors[0]["range"]["start"],
            json!({"line":1,"character":19})
        );
        assert_eq!(errors[0]["range"]["end"]["character"], 26);
        assert!(diagnostic(&bad.replace("missing", "42")).is_empty());
    }
}
