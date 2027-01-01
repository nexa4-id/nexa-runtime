//! SQLite access for trusted host callers. The VM has no filesystem SQL builtin.
use libsqlite3_sys as sql;
use serde_json::{json, Value};
use std::{
    ffi::{CStr, CString},
    ptr,
};

struct Connection(*mut sql::sqlite3);
impl Drop for Connection {
    fn drop(&mut self) {
        // SAFETY: this uniquely owned connection outlives its statement.
        unsafe {
            sql::sqlite3_close(self.0);
        }
    }
}
struct Statement(*mut sql::sqlite3_stmt);
impl Drop for Statement {
    fn drop(&mut self) {
        // SAFETY: only a successfully prepared statement is wrapped.
        unsafe {
            sql::sqlite3_finalize(self.0);
        }
    }
}
impl Connection {
    fn error(&self) -> String {
        // SAFETY: copy the connection-owned string before the next call.
        unsafe {
            CStr::from_ptr(sql::sqlite3_errmsg(self.0))
                .to_string_lossy()
                .into_owned()
        }
    }
}
/// Execute one trusted SQL statement with positional JSON scalar parameters.
/// Rows are arrays so duplicate column names remain distinguishable.
pub fn execute(path: &str, query: &str, params: &[Value]) -> Result<Value, String> {
    execute_on(&open(path)?, query, params)
}

/// Apply a bounded batch of trusted DML using one SQLite transaction.
pub fn batch(path: &str, query: &str, rows: &[Vec<Value>]) -> Result<Value, String> {
    if !(1..=10000).contains(&rows.len())
        || !matches!(
            query
                .split_whitespace()
                .next()
                .unwrap_or("")
                .to_ascii_uppercase()
                .as_str(),
            "INSERT" | "UPDATE" | "DELETE" | "REPLACE"
        )
    {
        return Err("expected 1-10000 rows and a single write statement".into());
    }
    let db = open(path)?;
    execute_on(&db, "PRAGMA foreign_keys=ON", &[])?;
    execute_on(&db, "BEGIN IMMEDIATE", &[])?;
    let mut changes = 0i64;
    for params in rows {
        // Dropping this private connection rolls back on any error.
        let result = execute_on(&db, query, params)?;
        changes += result["changes"].as_i64().ok_or("missing change count")?;
    }
    execute_on(&db, "COMMIT", &[])?;
    Ok(json!({"statements":rows.len(),"changes":changes}))
}

fn open(path: &str) -> Result<Connection, String> {
    let path = CString::new(path).map_err(|_| "invalid database path")?;
    let mut raw = ptr::null_mut();
    // SAFETY: input strings are NUL terminated and out pointers are valid.
    // All SQLite handles are thread-local here. The statement is dropped
    // before the connection, and all returned data is copied before stepping.
    unsafe {
        let rc = sql::sqlite3_open_v2(
            path.as_ptr(),
            &mut raw,
            sql::SQLITE_OPEN_READWRITE | sql::SQLITE_OPEN_CREATE,
            ptr::null(),
        );
        if raw.is_null() {
            return Err("cannot open SQLite database".into());
        }
        let db = Connection(raw);
        if rc != sql::SQLITE_OK {
            return Err(db.error());
        }
        sql::sqlite3_busy_timeout(db.0, 2000);
        sql::sqlite3_limit(db.0, sql::SQLITE_LIMIT_LENGTH, 8 * 1024 * 1024);
        Ok(db)
    }
}

fn execute_on(db: &Connection, query: &str, params: &[Value]) -> Result<Value, String> {
    let query = CString::new(query).map_err(|_| "invalid SQL")?;
    // SAFETY: db and query outlive the statement and all results are copied.
    unsafe {
        let mut st = ptr::null_mut();
        let mut tail = ptr::null();
        if sql::sqlite3_prepare_v2(db.0, query.as_ptr(), -1, &mut st, &mut tail) != sql::SQLITE_OK {
            return Err(db.error());
        }
        if st.is_null() {
            return Err("expected SQL statement".into());
        }
        let stmt = Statement(st);
        if !CStr::from_ptr(tail)
            .to_bytes()
            .iter()
            .all(u8::is_ascii_whitespace)
        {
            return Err("expected one SQL statement".into());
        }
        if sql::sqlite3_bind_parameter_count(stmt.0) as usize != params.len() {
            return Err("wrong number of SQL parameters".into());
        }
        for (i, v) in params.iter().enumerate() {
            let index = i as i32 + 1;
            let result = match v {
                Value::Null => sql::sqlite3_bind_null(stmt.0, index),
                Value::Bool(b) => sql::sqlite3_bind_int(stmt.0, index, i32::from(*b)),
                Value::Number(n) if n.is_i64() => {
                    sql::sqlite3_bind_int64(stmt.0, index, n.as_i64().unwrap())
                }
                Value::Number(n) if n.is_f64() => {
                    sql::sqlite3_bind_double(stmt.0, index, n.as_f64().unwrap())
                }
                Value::String(s) => sql::sqlite3_bind_text(
                    stmt.0,
                    index,
                    s.as_ptr().cast(),
                    s.len().try_into().map_err(|_| "parameter too long")?,
                    sql::SQLITE_TRANSIENT(),
                ),
                _ => return Err("expected scalar SQL parameter within signed range".into()),
            };
            if result != sql::SQLITE_OK {
                return Err(db.error());
            }
        }
        let n = sql::sqlite3_column_count(stmt.0);
        let mut columns = Vec::new();
        for i in 0..n {
            let name = sql::sqlite3_column_name(stmt.0, i);
            if name.is_null() {
                return Err(db.error());
            }
            columns.push(CStr::from_ptr(name).to_string_lossy().into_owned());
        }
        let mut rows = Vec::new();
        let mut remaining = 8 * 1024 * 1024usize;
        loop {
            match sql::sqlite3_step(stmt.0) {
                sql::SQLITE_DONE => break,
                sql::SQLITE_ROW => {}
                _ => return Err(db.error()),
            }
            if rows.len() >= 10000 {
                return Err("result exceeds 10000 rows".into());
            }
            remaining = remaining
                .checked_sub(n as usize * std::mem::size_of::<Value>())
                .ok_or("result too large")?;
            let mut row = Vec::new();
            for i in 0..n {
                row.push(match sql::sqlite3_column_type(stmt.0, i) {
                    sql::SQLITE_NULL => Value::Null,
                    sql::SQLITE_INTEGER => Value::from(sql::sqlite3_column_int64(stmt.0, i)),
                    sql::SQLITE_FLOAT => Value::Number(
                        serde_json::Number::from_f64(sql::sqlite3_column_double(stmt.0, i))
                            .ok_or("non-finite SQL value")?,
                    ),
                    sql::SQLITE_TEXT => {
                        let p = sql::sqlite3_column_text(stmt.0, i);
                        if p.is_null() {
                            return Err(db.error());
                        }
                        let len = sql::sqlite3_column_bytes(stmt.0, i) as usize;
                        remaining = remaining.checked_sub(len).ok_or("result too large")?;
                        let bytes = std::slice::from_raw_parts(p, len);
                        Value::String(
                            std::str::from_utf8(bytes)
                                .map_err(|_| "invalid UTF-8 in SQL text")?
                                .to_owned(),
                        )
                    }
                    _ => return Err("BLOB requires explicit SQL conversion".into()),
                });
            }
            rows.push(Value::Array(row));
        }
        Ok(json!({"columns":columns,"rows":rows,"changes":sql::sqlite3_changes(db.0)}))
    }
}
