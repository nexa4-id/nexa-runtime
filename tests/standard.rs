use nexa_runtime::{compiler, Vm};
fn run(body: &str) -> Result<Vec<String>, String> {
    let code = compiler::compile(&format!("fn main(){{{body}}}"))?;
    Ok(Vm::new(1).unwrap().run(&code)?.to_vec())
}
#[test]
fn text() {
    assert_eq!(
        run(r#"
let s=std.text.trim("  猫🙂abc  ");
print(std.text.slice(s,0,2));
print(std.text.len(s));
print(std.text.lower(std.text.upper("Hello")));
print(std.text.starts_with(s,"猫"));
print(std.text.ends_with(s,"bc"));
print(std.text.contains(s,"🙂"));
let p=std.text.split(std.text.replace("a-b","-",","),",");
print(std.text.join(p," "));
"#)
        .unwrap(),
        ["猫🙂", "5", "hello", "true", "true", "true", "a b"]
    );
}
#[test]
fn array_map_json() {
    assert_eq!(
        run(r#"
let a=std.array.append([1,2],3);
let m=std.map.put(std.map.empty(),"z",std.array.reverse(a));
let n=std.map.put(m,"a",0);
print(std.map.len(m));print(std.map.keys(n));print(std.map.values(n));
print(std.map.has(n,"a"));print(std.array.get(std.map.get(n,"z"),0));
print(std.array.sum(std.array.slice(a,1,3)));
print(std.array.len(a));print(std.json.is_null(std.json.parse("null")));
print(std.json.stringify(std.json.parse("[1,true]")));
"#)
        .unwrap(),
        [
            "1",
            r#"["a","z"]"#,
            "[0,[3,2,1]]",
            "true",
            "3",
            "5",
            "3",
            "true",
            "[1,true]"
        ]
    );
}
#[test]
fn math_convert_worker() {
    assert_eq!(run(r#"
let t=worker.submit { std.math.pow(2,3) };
print(worker.wait(t));print(std.math.sqrt(25));print(std.math.abs(-7));
print(std.math.floor(1.9));print(std.math.ceil(-1.2));print(std.math.round(2.5));
print(std.math.min(4,5));print(std.math.max(3,4));print(std.math.dot([2],[3]));print(std.math.sigmoid(0));
print(std.convert.int(" 45 "));print(std.convert.float("2.25"));print(std.convert.string(true));
print(std.array.sum([1,2.5]));print(std.convert.int(-2.9));
"#).unwrap(),["8","5","7","1","-1","3","4","4","6","0.5","45","2.25","true","3.5","-2"]);
}
#[test]
fn invalid_calls() {
    for expr in [
        "std.unknown.f()",
        "std.math.sqrt()",
        "std.math.sqrt(-1)",
        "std.array.sum([9223372036854775807,1])",
        "std.array.slice([],0,1)",
        "std.map.get([2],0)",
        r#"std.convert.float("NaN")"#,
        r#"std.text.slice("abc",-1,1)"#,
        r#"std.text.join([1],",")"#,
    ] {
        assert!(run(&format!("print({expr});")).is_err(), "{expr}");
    }
}
#[test]
fn std_local_remains_usable() {
    assert_eq!(
        run(r#"let std=put(map(),"field",3); print(std.field);"#).unwrap(),
        ["3"]
    );
}
