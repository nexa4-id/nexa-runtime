use std::{
    fs,
    io::{BufRead, BufReader},
    path::Path,
    process::{Child, Command, Stdio},
};
const KEY: &str = "test-only-publisher-key-for-loopback";
struct Server {
    child: Child,
    url: String,
}
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
impl Server {
    fn start(root: &Path) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_nexa"))
            .current_dir(root)
            .env("NEXA_TOKEN", KEY)
            .args(["registry", "data", "0"])
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut line = String::new();
        BufReader::new(child.stderr.take().unwrap())
            .read_line(&mut line)
            .unwrap();
        assert!(line.starts_with("http://127.0.0.1:"), "{line}");
        Self {
            child,
            url: line.trim().into(),
        }
    }
    fn cli(&self, dir: &Path, args: &[&str], ok: bool) -> String {
        let result = Command::new(env!("CARGO_BIN_EXE_nexa"))
            .current_dir(dir)
            .env("NEXA_REGISTRY", &self.url)
            .env("NEXA_TOKEN", KEY)
            .args(args)
            .output()
            .unwrap();
        assert_eq!(result.status.success(), ok, "{args:?} {result:?}");
        String::from_utf8(if ok { result.stdout } else { result.stderr }).unwrap()
    }
    fn publish(&self, d: &Path, name: &str, v: &str, req: serde_json::Value, src: &str) {
        fs::write(
            d.join("nexa.json"),
            serde_json::json!({"name":name,"version":v,"dependencies":{},"requires":req})
                .to_string(),
        )
        .unwrap();
        fs::write(d.join("lib.nx"), src).unwrap();
        self.cli(d, &["publish"], true);
    }
}
#[test]
fn registry_lifecycle() {
    let root = tempfile::tempdir().unwrap();
    let d = root.path();
    let mut s = Server::start(d);
    s.publish(
        d,
        "base",
        "1.0.0",
        serde_json::json!({}),
        "/// Add one.\nfn inc(n){return n+1;}",
    );
    assert!(s.cli(d, &["doc"], true).contains("Add one."));
    let bad = Command::new(env!("CARGO_BIN_EXE_nexa"))
        .current_dir(d)
        .env("NEXA_REGISTRY", &s.url)
        .env("NEXA_TOKEN", "invalid-test-credential-12345")
        .arg("publish")
        .output()
        .unwrap();
    assert!(!bad.status.success());
    assert!(String::from_utf8_lossy(&bad.stderr).contains("401"));
    let api = Command::new("curl")
        .args(["-q", "--noproxy", "127.0.0.1", "-fsS", "--max-time", "5"])
        .arg(format!("{}/v1/packages/base/1.0.0/api", s.url))
        .output()
        .unwrap();
    assert!(api.status.success());
    assert!(String::from_utf8_lossy(&api.stdout).contains("fn inc(n)"));
    assert!(s.cli(d, &["publish"], false).contains("409"));
    s.publish(
        d,
        "base",
        "2.0.0",
        serde_json::json!({}),
        "fn inc(n){return n+2;}",
    );
    s.publish(
        d,
        "client",
        "1.0.0",
        serde_json::json!({"base":"^1"}),
        "fn answer(){return inc(41);}",
    );
    let app = d.join("app");
    s.cli(d, &["init", "app"], true);
    s.cli(&app, &["install", "client"], true);
    fs::write(
        app.join("main.nx"),
        "import \"pkg:client\";\nfn main(){print(answer());}",
    )
    .unwrap();
    assert_eq!(s.cli(&app, &["run"], true).trim(), "42");
    let file = app.join("nexa.registry.lock");
    let old = fs::read_to_string(&file).unwrap();
    s.cli(&app, &["install", "base@2.0.0"], false);
    assert_eq!(fs::read_to_string(&file).unwrap(), old);
    s.child.kill().unwrap();
    s.cli(&app, &["install", "--locked"], true);
    s.cli(&app, &["verify"], true);
    s.cli(&app, &["remove", "client"], true);
    s.cli(&app, &["verify"], true);
    fs::write(
        app.join("nexa.json"),
        r#"{"name":"app","version":"0.1.0","requires":{"client":"*"},"dependencies":{}}"#,
    )
    .unwrap();
    fs::write(file, old.replace("inc(41)", "inc(1)")).unwrap();
    assert!(s.cli(&app, &["run"], false).contains("checksum"));
}
