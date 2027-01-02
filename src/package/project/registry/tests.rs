use super::*;
fn release(name: &str, v: &str, requirements: &[(&str, &str)]) -> Release {
    let source = format!("fn {name}() {{return 1;}}");
    Release {
        name: name.into(),
        version: v.into(),
        source: source.clone(),
        description: String::new(),
        api: document(&source).unwrap(),
        requires: requirements
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
    }
}
#[test]
fn backtracks_and_rejects_cycles() {
    let roots = Deps::from([("a".into(), "*".into()), ("b".into(), "*".into())]);
    let mut versions = vec![
        release("a", "1.0.0", &[("c", "^1")]),
        release("a", "2.0.0", &[("c", "^2")]),
        release("b", "1.0.0", &[("c", "~1.1")]),
        release("c", "1.1.2", &[]),
        release("c", "2.0.0", &[]),
    ];
    let result = solve(&versions, &roots).unwrap();
    assert_eq!(result["a"].version, "1.0.0");
    assert_eq!(result["c"].version, "1.1.2");
    versions[3].requires.insert("b".into(), "*".into());
    assert!(solve(&versions, &roots).is_err());
}
#[test]
fn curated_catalog_is_valid() {
    let data: Catalog =
        serde_json::from_str(include_str!("../../../../catalog/dist/index.json")).unwrap();
    let mut index = vec![];
    for r in data {
        accept(&mut index, r).unwrap();
    }
    for name in ["numbers", "metrics", "labels", "vectors", "responses"] {
        assert!(index.iter().any(|release| release.name == name));
    }
}
#[test]
fn rejects_false_documentation() {
    let mut r = release("demo", "1.0.0", &[]);
    r.api.clear();
    assert!(accept(&mut vec![], r).is_err());
}

#[test]
fn docs_include_generic_result_but_skip_anonymous_functions() {
    let api = document("fn id<T>(x: T) -> T {return x;} fn maker() -> closure {return fn(y){y};}")
        .unwrap();
    assert_eq!(api.len(), 2);
    assert_eq!(api[0].signature, "fn id<T>(x: T) -> T");
    assert_eq!(api[1].signature, "fn maker() -> closure");
}
