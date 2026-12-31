use super::project;
use std::{fs, path::Path};

pub(super) const HELLO: &str = include_str!("../../templates/hello.nx");

struct Template {
    name: &'static str,
    description: &'static str,
    source: &'static str,
    lesson: &'static str,
}

const TEMPLATES: &[Template] = &[
    Template {
        name: "hello", description: "Your first program",
        source: HELLO,
        lesson: "Expect HELLO, NEXA! Replace upper with lower in main.nx and run again.",
    },
    Template {
        name: "backend", description: "Local HTTP order calculator",
        source: include_str!("../../templates/backend.nx"),
        lesson: r#"Expect 36 with the sample order. Start the server with:
    nexa serve main.nx --port 8080
In another terminal, POST {"price":7,"quantity":4} to http://127.0.0.1:8080/run.
Expect ["28"]. Stop the server with Ctrl+C."#,
    },
    Template {
        name: "ai", description: "Compute classification loss and gradients",
        source: include_str!("../../examples/classifier-loss.nx"),
        lesson: "Expect loss near 0.126928 and a gradient matrix. Swap the labels [0,1] to [1,0] and compare the loss.",
    },
    Template {
        name: "automation", description: "Normalize a batch of labels",
        source: include_str!("../../templates/automation.nx"),
        lesson: "Expect new-order, ready-to-ship and delivered on separate lines. Add another label to the array.",
    },
    Template {
        name: "parallel", description: "Compute signal energy on two workers",
        source: include_str!("../../examples/parallel-energy.nx"),
        lesson: "Run nexa run --workers 2. Expect 7.75. Change 2.0 to 3.0 in the right signal and expect 12.75.",
    },
];

fn find(name: &str) -> Result<&'static Template, String> {
    TEMPLATES
        .iter()
        .find(|t| t.name == name)
        .ok_or_else(|| format!("unknown template '{name}', run nexa new --list"))
}

fn catalog() -> String {
    let mut out = String::from("nexa new DIRECTORY [--template NAME]\nnexa learn [NAME]\n");
    for t in TEMPLATES {
        out.push_str(&format!("\n  {:12} {}", t.name, t.description));
    }
    out
}

pub(super) fn command(cmd: &str, args: &[String]) -> Result<String, String> {
    match args {
        [flag] if matches!(flag.as_str(), "--list" | "--help") => return Ok(catalog()),
        [] if cmd == "learn" => return Ok(catalog()),
        [name] if cmd == "learn" => {
            let t = find(name)?;
            return Ok(format!(
                "{}\n\nnexa new demo --template {name}\ncd demo\nnexa run\n\n{}\n\n{}",
                t.description, t.source, t.lesson
            ));
        }
        _ if cmd == "learn" => return Err("usage: nexa learn [NAME]".into()),
        _ => {}
    }
    let (dir, template) = match args {
        [dir] => (dir, "hello"),
        [dir, flag, name] if flag == "--template" => (dir, name.as_str()),
        [flag, name, dir] if flag == "--template" => (dir, name.as_str()),
        _ => return Err(catalog()),
    };
    let t = find(template)?;
    if dir.starts_with('-') || Path::new(dir).file_name().is_none() {
        return Err("expected a new project directory".into());
    }
    let path = Path::new(dir);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::create_dir(path).map_err(|e| format!("cannot create {dir}: {e}"))?;
    let created = project::init(path, "main.nx", t.source)?;
    Ok(format!(
        "{created} ({template})\nOpen {dir} and run:\n  nexa check\n  nexa run\n\n{}",
        t.lesson
    ))
}
