//! Native single-query adapters for libpq and MariaDB Connector/C 3.x.
use super::*;
use serde_json::json;
use std::{
    env,
    ffi::{c_ulong, CStr},
    ptr::null,
};
type R<T> = Result<T, String>;
struct Handle(Ptr, unsafe extern "C" fn(Ptr));
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe { (self.1)(self.0) }
    }
}
fn handle(p: Ptr, free: unsafe extern "C" fn(Ptr)) -> R<Handle> {
    if p.is_null() {
        Err("Database client request failed".into())
    } else {
        Ok(Handle(p, free))
    }
}
fn cs(s: &str) -> R<CString> {
    CString::new(s).map_err(|_| "NUL in database argument".into())
}
fn setting(key: &str) -> R<CString> {
    cs(&env::var(key).map_err(|_| format!("Set {key}"))?)
}
struct Config {
    host: CString,
    port: u16,
    user: CString,
    password: CString,
    name: CString,
    local: bool,
}
fn statement(sql: &str, count: usize, pg: bool) -> R<String> {
    if count == 0 {
        return Ok(sql.into());
    }
    let mut tokens = sql.split("%s");
    let mut out = tokens.next().unwrap().to_owned();
    for i in 1..=count {
        out.push_str(&if pg { format!("${i}") } else { "?".into() });
        out.push_str(tokens.next().ok_or("missing %s placeholder")?);
    }
    if tokens.next().is_some() {
        return Err("extra %s placeholder".into());
    }
    Ok(out)
}
pub(super) fn run(engine: &str, input: &Value) -> R<Value> {
    request(engine, input, &mut Client::default())
}

// A client belongs to one OS thread for its entire lifetime.
#[derive(Default)]
struct Client {
    db: Option<Handle>,
    lib: Option<Library>,
}

fn request(engine: &str, input: &Value, client: &mut Client) -> R<Value> {
    let pg = match engine {
        "postgres" => true,
        "mysql" => false,
        _ => return Err("expected postgres or mysql".into()),
    };
    let sql = input["sql"]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .ok_or("expected sql")?;
    let args = match input.get("params") {
        None => &[][..],
        Some(Value::Array(v)) if v.len() <= 256 => v,
        _ => return Err("expected up to 256 parameters".into()),
    };
    if args.iter().any(|v| v.is_array() || v.is_object()) {
        return Err("expected scalar parameters".into());
    }
    let query = statement(sql, args.len(), pg)?;
    let host = env::var("NEXA_DB_HOST").unwrap_or_else(|_| "127.0.0.1".into());
    let port = env::var("NEXA_DB_PORT")
        .unwrap_or_else(|_| if pg { "5432" } else { "3306" }.into())
        .parse::<u16>()
        .ok()
        .filter(|p| *p != 0)
        .ok_or("invalid port")?;
    let cfg = Config {
        local: matches!(host.as_str(), "127.0.0.1" | "::1"),
        host: cs(&host)?,
        port,
        user: setting("NEXA_DB_USER")?,
        password: setting("NEXA_DB_PASSWORD")?,
        name: setting("NEXA_DB_NAME")?,
    };
    // All strings and parameter arrays outlive the synchronous client calls.
    let output = unsafe {
        if pg {
            postgres(client, &cfg, &query, args)
        } else {
            mysql(client, &cfg, &query, args)
        }
    }?;
    if output.to_string().len() > 4194304 {
        return Err("database response exceeds 4 MiB".into());
    }
    Ok(output)
}
fn cell(bytes: &[u8], number: bool) -> R<Value> {
    let text = std::str::from_utf8(bytes).map_err(|_| "non-UTF8 result")?;
    if number {
        if let Ok(n) = text.parse::<serde_json::Number>() {
            return Ok(Value::Number(n));
        }
    }
    Ok(Value::String(text.into()))
}
unsafe fn postgres(client: &mut Client, cfg: &Config, sql: &str, args: &[Value]) -> R<Value> {
    if client.lib.is_none() {
        client.lib = Some(Library::open(
            "NEXA_LIBPQ",
            "libpq.so.5",
            "libpq.5.dylib",
            "libpq.dll",
        )?);
    }
    let l = client.lib.as_ref().unwrap();
    if client.db.is_none() {
        let keys = [
            c"host",
            c"port",
            c"user",
            c"password",
            c"dbname",
            c"sslmode",
            c"connect_timeout",
            c"options",
            c"client_encoding",
        ];
        let port = cs(&cfg.port.to_string())?;
        let values: [&CStr; 9] = [
            &cfg.host,
            &port,
            &cfg.user,
            &cfg.password,
            &cfg.name,
            if cfg.local { c"prefer" } else { c"verify-full" },
            c"8",
            c"-c statement_timeout=15000",
            c"UTF8",
        ];
        let pointers = |a: [&CStr; 9]| {
            a.iter()
                .map(|x| x.as_ptr())
                .chain([null()])
                .collect::<Vec<_>>()
        };
        let db = handle(
            api!(
                l,
                PQconnectdbParams,
                unsafe extern "C" fn(*const Str, *const Str, i32) -> Ptr
            )(pointers(keys).as_ptr(), pointers(values).as_ptr(), 0),
            api!(l, PQfinish, unsafe extern "C" fn(Ptr)),
        )?;
        if api!(l, PQstatus, unsafe extern "C" fn(Ptr) -> i32)(db.0) != 0 {
            return Err("PostgreSQL connection failed".into());
        }
        client.db = Some(db);
    }
    let db = client.db.as_ref().unwrap();
    let params = args
        .iter()
        .map(|v| match v {
            Value::Null => Ok(None),
            Value::String(s) => cs(s).map(Some),
            _ => cs(&v.to_string()).map(Some),
        })
        .collect::<R<Vec<_>>>()?;
    let data = params
        .iter()
        .map(|v| v.as_ref().map_or(null(), |s| s.as_ptr()))
        .collect::<Vec<_>>();
    let exec = api!(
        l,
        PQexecParams,
        unsafe extern "C" fn(
            Ptr,
            Str,
            i32,
            *const u32,
            *const Str,
            *const i32,
            *const i32,
            i32,
        ) -> Ptr
    );
    let result = handle(
        exec(
            db.0,
            cs(sql)?.as_ptr(),
            args.len() as i32,
            null(),
            data.as_ptr(),
            null(),
            null(),
            0,
        ),
        api!(l, PQclear, unsafe extern "C" fn(Ptr)),
    )?;
    let p = result.0;
    match api!(l, PQresultStatus, unsafe extern "C" fn(Ptr) -> i32)(p) {
        1 => {
            let n = CStr::from_ptr(api!(l, PQcmdTuples, unsafe extern "C" fn(Ptr) -> Str)(p))
                .to_string_lossy();
            return Ok(json!({"affected":n.parse::<u64>().unwrap_or(0)}));
        }
        2 => {}
        _ => return Err("PostgreSQL query rejected".into()),
    }
    let count = api!(l, PQntuples, unsafe extern "C" fn(Ptr) -> i32)(p);
    let width = api!(l, PQnfields, unsafe extern "C" fn(Ptr) -> i32)(p);
    if count > 1000 || width > 1024 {
        return Err("database result limit".into());
    }
    let name = api!(l, PQfname, unsafe extern "C" fn(Ptr, i32) -> Str);
    let kind = api!(l, PQftype, unsafe extern "C" fn(Ptr, i32) -> u32);
    let missing = api!(l, PQgetisnull, unsafe extern "C" fn(Ptr, i32, i32) -> i32);
    let get = api!(l, PQgetvalue, unsafe extern "C" fn(Ptr, i32, i32) -> Str);
    let columns = (0..width)
        .map(|i| CStr::from_ptr(name(p, i)).to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    let mut rows = Vec::new();
    for i in 0..count {
        let mut row = Vec::new();
        for j in 0..width {
            if missing(p, i, j) != 0 {
                row.push(Value::Null);
                continue;
            }
            let text = CStr::from_ptr(get(p, i, j)).to_bytes();
            row.push(match kind(p, j) {
                16 => Value::Bool(text == b"t"),
                id => cell(text, matches!(id, 20 | 21 | 23 | 700 | 701 | 1700))?,
            });
        }
        rows.push(row);
    }
    Ok(json!({"columns":columns,"rows":rows}))
}
// MYSQL_FIELD prefix from MariaDB Connector/C 3.x. Use the accessor for each
// field so the trailing extension and the stride are owned by the client.
#[repr(C)]
struct Field {
    names: [Str; 7],
    lengths: [c_ulong; 2],
    metadata: [u32; 10],
    kind: u32,
}
fn literal(v: &Value) -> String {
    match v {
        Value::Null => "NULL".into(),
        Value::String(s) => {
            let mut hex = String::new();
            for b in s.bytes() {
                use std::fmt::Write;
                write!(hex, "{b:02x}").unwrap();
            }
            format!("CONVERT(X'{hex}' USING utf8mb4)")
        }
        _ => v.to_string(),
    }
}
unsafe fn mysql(client: &mut Client, cfg: &Config, sql: &str, args: &[Value]) -> R<Value> {
    if client.lib.is_none() {
        client.lib = Some(Library::open(
            "NEXA_LIBMARIADB",
            "libmariadb.so.3",
            "libmariadb.3.dylib",
            "libmariadb.dll",
        )?);
    }
    let l = client.lib.as_ref().unwrap();
    if client.db.is_none() {
        let init = api!(l, mysql_init, unsafe extern "C" fn(Ptr) -> Ptr);
        let db = handle(
            init(null_mut()),
            api!(l, mysql_close, unsafe extern "C" fn(Ptr)),
        )?;
        let options = api!(
            l,
            mysql_options,
            unsafe extern "C" fn(Ptr, i32, *const c_void) -> i32
        );
        let set = |key, p| {
            if options(db.0, key, p) == 0 {
                Ok(())
            } else {
                Err("MySQL client option failed")
            }
        };
        for (key, n) in [(0, 8u32), (11, 15), (12, 15), (8, 0)] {
            set(key, (&n as *const u32).cast())?;
        }
        set(7, c"utf8mb4".as_ptr().cast())?;
        let ca;
        if !cfg.local {
            ca = setting("NEXA_DB_CA")?;
            set(27, ca.as_ptr().cast())?;
            for key in [21, 38] {
                set(key, (&1u8 as *const u8).cast())?;
            }
        }
        let connect = api!(
            l,
            mysql_real_connect,
            unsafe extern "C" fn(Ptr, Str, Str, Str, Str, u32, Str, c_ulong) -> Ptr
        );
        if connect(
            db.0,
            cfg.host.as_ptr(),
            cfg.user.as_ptr(),
            cfg.password.as_ptr(),
            cfg.name.as_ptr(),
            cfg.port.into(),
            null(),
            0,
        )
        .is_null()
        {
            return Err("MySQL connection failed".into());
        }
        client.db = Some(db);
    }
    let db = client.db.as_ref().unwrap();
    let query = api!(l, mysql_query, unsafe extern "C" fn(Ptr, Str) -> i32);
    let send = |s: &str| -> R<()> {
        if query(db.0, cs(s)?.as_ptr()) != 0 {
            return Err("MySQL query rejected".into());
        }
        Ok(())
    };
    // SQL text and scalar data travel separately. No raw string parameter
    // becomes SQL syntax, even with NO_BACKSLASH_ESCAPES enabled.
    let mut vars = vec![format!("@nexa_sql={}", literal(&Value::String(sql.into())))];
    let mut names = Vec::new();
    for (i, v) in args.iter().enumerate() {
        names.push(format!("@nx{i}"));
        vars.push(format!("@nx{i}={}", literal(v)));
    }
    send(&format!("SET {}", vars.join(",")))?;
    send("PREPARE nexa_stmt FROM @nexa_sql")?;
    if names.is_empty() {
        send("EXECUTE nexa_stmt")?;
    } else {
        send(&format!("EXECUTE nexa_stmt USING {}", names.join(",")))?;
    }
    let width = api!(l, mysql_field_count, unsafe extern "C" fn(Ptr) -> u32)(db.0);
    if width == 0 {
        let n = api!(l, mysql_affected_rows, unsafe extern "C" fn(Ptr) -> u64)(db.0);
        return Ok(json!({"affected":n}));
    }
    if width > 1024 {
        return Err("column limit".into());
    }
    let res = handle(
        api!(l, mysql_use_result, unsafe extern "C" fn(Ptr) -> Ptr)(db.0),
        api!(l, mysql_free_result, unsafe extern "C" fn(Ptr)),
    )?;
    let field = api!(
        l,
        mysql_fetch_field_direct,
        unsafe extern "C" fn(Ptr, u32) -> *const Field
    );
    let fetch = api!(l, mysql_fetch_row, unsafe extern "C" fn(Ptr) -> *const Str);
    let lengths = api!(
        l,
        mysql_fetch_lengths,
        unsafe extern "C" fn(Ptr) -> *const c_ulong
    );
    let mut columns = Vec::new();
    let mut numeric = Vec::new();
    for i in 0..width {
        let f = field(res.0, i).as_ref().ok_or("invalid metadata")?;
        columns.push(CStr::from_ptr(f.names[0]).to_string_lossy().into_owned());
        numeric.push(matches!(f.kind, 0..=5 | 8 | 9 | 13 | 246));
    }
    let mut rows = Vec::new();
    let mut budget = 4194304usize;
    loop {
        let ptr = fetch(res.0);
        if ptr.is_null() {
            break;
        }
        if rows.len() == 1000 {
            return Err("row limit".into());
        }
        let lens = lengths(res.0);
        if lens.is_null() {
            return Err("invalid row".into());
        }
        let mut row = Vec::new();
        for (j, &num) in numeric.iter().enumerate() {
            let val = *ptr.add(j);
            let len = *lens.add(j) as usize;
            budget = budget.checked_sub(len).ok_or("response limit")?;
            row.push(if val.is_null() {
                Value::Null
            } else {
                cell(std::slice::from_raw_parts(val.cast(), len), num)?
            });
        }
        rows.push(row);
    }
    if api!(l, mysql_errno, unsafe extern "C" fn(Ptr) -> u32)(db.0) != 0 {
        return Err("MySQL read failed".into());
    }
    Ok(json!({"columns":columns,"rows":rows}))
}
// Reset before handing a successful session to another caller. A reset
// failure discards the connection, never replays a committed statement.
unsafe fn reset(client: &Client, pg: bool) -> R<()> {
    let l = client.lib.as_ref().unwrap();
    let p = client.db.as_ref().unwrap().0;
    if pg {
        if api!(l, PQtransactionStatus, unsafe extern "C" fn(Ptr) -> i32)(p) != 0 {
            return Err("transaction left open".into());
        }
        let result = handle(
            api!(l, PQexec, unsafe extern "C" fn(Ptr, Str) -> Ptr)(p, c"DISCARD ALL".as_ptr()),
            api!(l, PQclear, unsafe extern "C" fn(Ptr)),
        )?;
        if api!(l, PQresultStatus, unsafe extern "C" fn(Ptr) -> i32)(result.0) != 1 {
            return Err("reset failed".into());
        }
    } else if api!(l, mysql_reset_connection, unsafe extern "C" fn(Ptr) -> i32)(p) != 0
        || api!(
            l,
            mysql_set_character_set,
            unsafe extern "C" fn(Ptr, Str) -> i32
        )(p, c"utf8mb4".as_ptr())
            != 0
    {
        return Err("reset failed".into());
    }
    Ok(())
}

pub(super) fn pool(args: &[String]) -> R<()> {
    use crossbeam_channel::bounded;
    use std::io::{BufRead, Write};
    let [engine, size] = args else {
        return Err("expected backend and pool size".into());
    };
    if !matches!(engine.as_str(), "postgres" | "mysql") {
        return Err("expected postgres or mysql".into());
    }
    let size = size
        .parse::<usize>()
        .ok()
        .filter(|n| (1..=16).contains(n))
        .ok_or("expected size 1..16")?;
    std::thread::scope(|scope| {
        let mut workers = Vec::new();
        for _ in 0..size {
            let (tx, jobs) = bounded::<Value>(1);
            let (output, rx) = bounded(1);
            scope.spawn(move || {
                let mut client = Client::default();
                for item in jobs {
                    let result = request(engine, &item, &mut client);
                    if result.is_err() || unsafe { reset(&client, engine == "postgres") }.is_err() {
                        client.db = None;
                    }
                    let reply = match result {
                        Ok(value) => json!({"ok":true,"result":value}),
                        Err(e) => json!({"ok":false,"error":e}),
                    };
                    if output.send(reply).is_err() {
                        break;
                    }
                }
            });
            workers.push((tx, rx));
        }
        let mut stdin = std::io::stdin().lock();
        let mut stdout = std::io::stdout().lock();
        let mut line = Vec::new();
        loop {
            line.clear();
            if stdin
                .by_ref()
                .take(65537)
                .read_until(b'\n', &mut line)
                .map_err(|e| e.to_string())?
                == 0
            {
                return Ok(());
            }
            if line.len() > 65536 {
                return Err("batch exceeds 64 KiB".into());
            }
            let batch: Vec<Value> = serde_json::from_slice(&line).map_err(|e| e.to_string())?;
            if !(1..=64).contains(&batch.len()) {
                return Err("expected 1..64 requests".into());
            }
            let mut sep = "[";
            for chunk in batch.chunks(size) {
                for ((tx, _), item) in workers.iter().zip(chunk) {
                    tx.send(item.clone()).map_err(|_| "worker stopped")?;
                }
                for (_, rx) in &workers[..chunk.len()] {
                    let result = rx.recv().map_err(|_| "worker stopped")?;
                    write!(stdout, "{sep}{result}").map_err(|e| e.to_string())?;
                    sep = ",";
                }
            }
            writeln!(stdout, "]")
                .and_then(|_| stdout.flush())
                .map_err(|e| e.to_string())?;
        }
    })
}

#[test]
fn parameter_boundaries() {
    assert_eq!(statement("SELECT %s,%s", 2, true).unwrap(), "SELECT $1,$2");
    assert!(statement("SELECT %s", 2, false).is_err());
    assert_eq!(literal(&json!("a'b")), "CONVERT(X'612762' USING utf8mb4)");
}
