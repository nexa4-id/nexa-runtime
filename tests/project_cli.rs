use std::{fs, path::Path, process::Command};
fn cli(dir: &Path, args: &[&str], success: bool) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_nexa"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap();
    assert_eq!(out.status.success(), success, "{args:?} {out:?}");
    String::from_utf8(if success { out.stdout } else { out.stderr })
        .unwrap()
        .trim()
        .to_owned()
}
fn project() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    cli(d.path(), &["init"], true);
    fs::write(d.path().join("lib.nx"), "fn greet(){return 42;}").unwrap();
    d
}
#[test]
fn lifecycle() {
    let temp = project();
    let d = temp.path();
    assert_eq!(cli(d, &["run", "--workers", "1"], true), "HELLO, NEXA!");
    cli(d, &["add", "hello@1.2.3", "lib.nx"], true);
    assert!(cli(d, &["list"], true).contains("hello@1.2.3"));
    fs::write(
        d.join("main.nx"),
        "import \"pkg:hello\";\nimport \"pkg:hello\";\nfn main(){print(greet());}",
    )
    .unwrap();
    assert_eq!(cli(d, &["run"], true), "42");
    cli(d, &["verify"], true);
    let lock = fs::read(d.join("nexa.lock")).unwrap();
    let cached = fs::read_dir(d.join(".nexa"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    fs::remove_file(&cached).unwrap();
    cli(d, &["check"], false);
    cli(d, &["install", "--locked"], true);
    assert_eq!(lock, fs::read(d.join("nexa.lock")).unwrap());
    fs::write(&cached, "fn greet(){return 88;}").unwrap();
    assert!(cli(d, &["run"], false).contains("checksum"));
    cli(d, &["verify"], false);
    fs::remove_file(cached).unwrap();
    cli(d, &["install"], true);
    cli(d, &["bundle", "main.nx", "--output", "app.nx"], true);
    cli(d, &["remove", "hello"], true);
    cli(d, &["run"], false);
    assert_eq!(cli(d, &["run", "app.nx"], true), "42");
    assert!(d.join("lib.nx").is_file());
}
#[test]
fn change_requires_explicit_update() {
    let temp = project();
    let d = temp.path();
    cli(d, &["add", "demo@0.1.0", "lib.nx"], true);
    let lock = fs::read(d.join("nexa.lock")).unwrap();
    fs::write(d.join("lib.nx"), "fn greet(){return 2;}").unwrap();
    cli(d, &["install", "--locked"], false);
    cli(d, &["install"], false);
    assert_eq!(lock, fs::read(d.join("nexa.lock")).unwrap());
    cli(d, &["update"], true);
    assert_ne!(lock, fs::read(d.join("nexa.lock")).unwrap());
    cli(d, &["install", "--locked"], true);
}
#[test]
fn invalid_input_preserves_files() {
    let temp = project();
    let d = temp.path();
    let file = fs::read(d.join("nexa.json")).unwrap();
    cli(d, &["init"], false);
    for id in ["../escape@1.0.0", "a@2", "a@1.0.x", "@1.0.0"] {
        cli(d, &["add", id, "lib.nx"], false);
    }
    cli(d, &["add", "app@1.0.0", "main.nx"], false);
    cli(d, &["remove", "unknown"], false);
    assert_eq!(file, fs::read(d.join("nexa.json")).unwrap());
}
#[test]
fn nested_local_files_and_two_packages() {
    let temp = project();
    let d = temp.path();
    fs::write(
        d.join("wrapper.nx"),
        "import \"lib.nx\";\nfn hi(){return greet();}",
    )
    .unwrap();
    fs::write(d.join("second.nx"), "fn two(){return 2;}").unwrap();
    cli(d, &["add", "z@1.0.0", "wrapper.nx"], true);
    cli(d, &["add", "a@1.0.0", "second.nx"], true);
    cli(d, &["install", "--locked"], true);
    fs::write(
        d.join("main.nx"),
        "import \"pkg:z\";\nimport \"pkg:a\";\nfn main(){print(hi()+two());}",
    )
    .unwrap();
    assert_eq!(cli(d, &["run"], true), "44");
    fs::remove_file(d.join("nexa.lock")).unwrap();
    cli(d, &["install", "--locked"], false);
    cli(d, &["install"], true);
    cli(d, &["verify"], true);
}

#[test]
fn offline_templates_are_runnable() {
    let root = tempfile::tempdir().unwrap();
    let d = root.path();
    let list = cli(d, &["new", "--list"], true);
    assert_eq!(list, cli(d, &["learn"], true));
    for (name, expected) in [
        ("hello", "HELLO, NEXA!"),
        ("backend", "36"),
        ("automation", "new-order\nready-to-ship\ndelivered"),
        ("parallel", "7.75"),
        ("ai", "0.126928"),
    ] {
        assert!(list.contains(name));
        let lesson = cli(d, &["learn", name], true);
        assert!(lesson.contains("fn main()"));
        assert!(!d.join("demo").exists());
        cli(d, &["new", name, "--template", name], true);
        let app = d.join(name);
        cli(&app, &["check"], true);
        cli(&app, &["verify"], true);
        let output = cli(&app, &["run", "--workers", "2"], true);
        if name == "ai" {
            assert!(output.starts_with(expected), "{output}");
        } else {
            assert_eq!(output.replace("\r\n", "\n"), expected);
        }
        if name != "hello" {
            assert!(cli(&app, &["test"], true).contains("2 passed, 0 failed"));
            assert!(fs::read_to_string(app.join("README.md"))
                .unwrap()
                .contains("nexa run --input input.json"));
            let run = cli(&app, &["run", "--input", "input.json"], true).replace("\r\n", "\n");
            match name {
                "backend" => assert_eq!(run, "28"),
                "ai" => assert!(run.starts_with("2.126928"), "{run}"),
                "automation" => assert_eq!(run, "in-transit\nout-for-delivery"),
                "parallel" => assert_eq!(run, "12.75"),
                _ => unreachable!(),
            }
        }
        if name == "backend" {
            fs::write(app.join("order.json"), r#"{"price":7,"quantity":0}"#).unwrap();
            assert!(cli(&app, &["run", "--input", "order.json"], false).contains("quantity"));
        }
    }
}

#[test]
fn new_requires_a_fresh_directory_and_valid_template() {
    let root = tempfile::tempdir().unwrap();
    let d = root.path();
    for args in [
        vec!["new"],
        vec!["new", "--template"],
        vec!["new", "bad", "--template", "missing"],
        vec!["new", "bad", "--wrong", "ai"],
        vec!["learn", "missing"],
    ] {
        cli(d, &args, false);
    }
    assert_eq!(fs::read_dir(d).unwrap().count(), 0);
    cli(d, &["new", "demo"], true);
    let main = d.join("demo/main.nx");
    fs::write(&main, "keep me").unwrap();
    cli(d, &["new", "demo", "--template", "backend"], false);
    assert_eq!(fs::read_to_string(main).unwrap(), "keep me");
    cli(d, &["new", "--template", "parallel", "nested/my app"], true);
    assert_eq!(cli(&d.join("nested/my app"), &["run"], true), "7.75");
}

#[test]
fn academy_grades_multiple_inputs_and_tracks_current_answers() {
    let root = tempfile::tempdir().unwrap();
    let d = root.path();
    cli(d, &["learn", "progress"], false);
    cli(d, &["learn", "start", "course"], true);
    let dir = d.join("course");
    cli(&dir, &["learn", "check", "0"], false);
    cli(&dir, &["learn", "check", "7"], false);
    assert!(cli(&dir, &["learn", "progress"], true).starts_with("0/6"));
    let fixes = [
        ("print(hours);", "print(hours * 60);"),
        ("total + 1", "total + i"),
        ("        return self.cents;", "        if (self.discount > self.cents) { return 0; } return self.cents - self.discount;"),
        ("{ b };", "{ b * b };"),
        ("return weight;", "return weight - 0.1 * gradient;"),
        ("return subtotal;", "if (subtotal < 100) { return subtotal + 5; } return subtotal;"),
    ];
    for (i, (before, after)) in fixes.iter().enumerate() {
        let n = (i + 1).to_string();
        let path = dir.join(format!("0{n}.nx"));
        let starter = fs::read_to_string(&path).unwrap();
        assert!(cli(&dir, &["learn", "lesson", &n], true).contains("TODO"));
        assert!(cli(&dir, &["learn", "check", &n], false).contains("Expected"));
        let answer = starter
            .replace(before, after)
            .replace(" - worker.wait", " + worker.wait");
        fs::write(&path, &answer).unwrap();
        let score = cli(&dir, &["learn", "check", &n], true);
        assert!(score.contains(&format!("{n}/6 passed")), "{score}");
    }
    cli(d, &["learn", "start", "course"], false);
    assert!(cli(&dir, &["learn", "progress"], true).starts_with("6/6"));
    let first = dir.join("01.nx");
    let original = fs::read_to_string(&first).unwrap();
    fs::write(&first, "fn main(){print(120);}").unwrap();
    assert!(cli(&dir, &["learn", "check", "1"], false).contains("input 0"));
    let status = cli(&dir, &["learn", "progress"], true);
    assert!(status.starts_with("5/6") && status.contains("recheck"));
    fs::write(&first, "fn main(").unwrap();
    cli(&dir, &["learn", "check", "1"], false);
    fs::write(&first, original).unwrap();
    assert!(cli(&dir, &["learn", "check", "1"], true).contains("6/6 passed"));
}

#[test]
fn staged_catalog_is_append_only() {
    let root = tempfile::tempdir().unwrap();
    let d = root.path();
    cli(d, &["init", "--lib", "demo"], true);
    let dir = d.join("demo");
    let index = d.join("index.json");
    fs::write(&index, "[]").unwrap();
    let args = ["publish", "--catalog", "../index.json"];
    assert!(cli(&dir, &args, true).contains("staged demo@0.1.0"));
    let saved = fs::read(&index).unwrap();
    assert!(cli(&dir, &args, false).contains("duplicate"));
    assert_eq!(saved, fs::read(index).unwrap());
    cli(&dir, &["publish", "--catalog", "nexa.json"], false);
}
