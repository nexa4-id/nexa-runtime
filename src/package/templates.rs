use super::project;
use std::{fs, io::Write, path::Path};

pub(super) const HELLO: &str = include_str!("../../templates/hello.nx");

struct Sample {
    json: &'static str,
    expected: &'static str,
    guidance: &'static str,
}

struct Template {
    sample: Option<Sample>,
    name: &'static str,
    description: &'static str,
    source: &'static str,
    lesson: &'static str,
}

const TEMPLATES: &[Template] = &[
    Template {
        sample: None,
        name: "hello", description: "Your first program",
        source: HELLO,
        lesson: "Expect HELLO, NEXA! Replace upper with lower in main.nx and run again.",
    },
    Template {
        sample: Some(Sample {
            json: r#"{"price":7,"quantity":4}"#,
            expected: "28",
            guidance: "Use a nonnegative price and positive quantity. The server is for local testing.\n\nGunakan harga minimal nol dan jumlah positif. Server ini untuk pengujian lokal.",
        }),
        name: "backend", description: "Local HTTP order calculator",
        source: include_str!("../../templates/backend.nx"),
        lesson: r#"Expect 36 with the sample order. Start the server with:
    nexa serve main.nx --port 8080
In another terminal, POST {"price":7,"quantity":4} to http://127.0.0.1:8080/run.
Expect ["28"]. Stop the server with Ctrl+C."#,
    },
    Template {
        sample: Some(Sample {
            json: r#"{"features":[[1,0],[0,1]],"labels":[1,0]}"#,
            expected: "2.126928... + gradient",
            guidance: "Each row has two features and one label (0 or 1). Compare the loss with the default labels. Weights stay fixed.\n\nSetiap baris punya dua fitur dan satu label (0 atau 1). Bandingkan loss dengan label bawaan. Bobot tetap.",
        }),
        name: "ai", description: "Compute classification loss and gradients",
        source: include_str!("../../templates/ai.nx"),
        lesson: "Expect loss near 0.126928 and a gradient matrix. Swap the labels [0,1] to [1,0] and compare the loss.",
    },
    Template {
        sample: Some(Sample {
            json: r#"[" In Transit ", "  ", "OUT For Delivery"]"#,
            expected: "in-transit\nout-for-delivery",
            guidance: "Supply an array of strings. Blank labels are skipped. Each result occupies one line.\n\nMasukkan daftar teks. Program melewati label kosong dan mencetak satu hasil per baris.",
        }),
        name: "automation", description: "Normalize a batch of labels",
        source: include_str!("../../templates/automation.nx"),
        lesson: "Expect new-order, ready-to-ship and delivered on separate lines. Add another label to the array.",
    },
    Template {
        sample: Some(Sample {
            json: r#"{"left":[0.5,1.0,1.5],"right":[3.0,0.5]}"#,
            expected: "12.75",
            guidance: "Use two numeric arrays. Try --workers 1 and --workers 2 with the same input.\n\nGunakan dua daftar angka. Bandingkan hasil dengan satu dan dua worker.",
        }),
        name: "parallel", description: "Compute signal energy on two workers",
        source: include_str!("../../templates/parallel.nx"),
        lesson: "Run nexa run --workers 2. Expect 7.75. Change 2.0 to 3.0 in the right signal and expect 12.75.",
    },
];

fn write_new(path: &Path, content: &str) -> Result<(), String> {
    fs::File::create_new(path)
        .and_then(|mut file| file.write_all(content.as_bytes()))
        .map_err(|e| format!("{}: {e}", path.display()))
}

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
    if let Some(sample) = &t.sample {
        write_new(&path.join("input.json"), &format!("{}\n", sample.json))?;
        let guide = format!(
            "# {}\n\n```sh\nnexa check\nnexa test\nnexa run\nnexa run --input input.json\n```\n\n{}\n\n## input.json\n\n{}\n\nExpected output / Hasil contoh\n\n```text\n{}\n```\n",
            t.description, t.lesson, sample.guidance, sample.expected
        );
        write_new(&path.join("README.md"), &guide)?;
        return Ok(format!("{created} ({template})\nOpen {dir} and run:\n  nexa check\n  nexa test\n  nexa run\n  nexa run --input input.json\n\n{}\nSee README.md for the exercise.", t.lesson));
    }
    Ok(format!(
        "{created} ({template})\nOpen {dir} and run:\n  nexa check\n  nexa run\n\n{}",
        t.lesson
    ))
}
