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
            vec![
                json!({"range":{"start":position(text,offset),"end":position(text,offset.saturating_add(1))},"message":message,"severity":1,"source":"Nexa"}),
            ]
        }
    }
}
fn completions() -> Value {
    let mut items: Vec<_> = standard_functions()
        .iter()
        .map(|(name, n)| json!({"label":name,"kind":3,"detail":format!("{n} arguments")}))
        .collect();
    for k in [
        "let", "fn", "return", "while", "if", "else", "print", "struct", "enum", "match", "async",
        "await", "try", "break", "continue",
    ] {
        items.push(json!({"label":k,"kind":14}));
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
                    json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":uri,"diagnostics":errors}}),
                )?;
                continue;
            }
            "textDocument/completion" => completions(),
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
