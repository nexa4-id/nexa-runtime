//! Host-only, parameterized queries over the system ODBC 3 manager.
use serde_json::{json, Value};
use std::{
    env,
    ffi::{c_void, CString},
    ptr,
};
type Handle = *mut c_void;

#[cfg_attr(windows, link(name = "odbc32"))]
#[cfg_attr(not(windows), link(name = "odbc"))]
extern "system" {
    fn SQLAllocHandle(kind: i16, parent: Handle, out: *mut Handle) -> i16;
    fn SQLFreeHandle(kind: i16, h: Handle) -> i16;
    fn SQLSetEnvAttr(h: Handle, key: i32, value: Handle, len: i32) -> i16;
    #[cfg_attr(windows, link_name = "SQLConnectA")]
    fn SQLConnect(
        h: Handle,
        dsn: *const u8,
        n: i16,
        user: *const u8,
        m: i16,
        pass: *const u8,
        p: i16,
    ) -> i16;
    fn SQLDisconnect(h: Handle) -> i16;
    #[cfg_attr(windows, link_name = "SQLGetInfoA")]
    fn SQLGetInfo(h: Handle, key: u16, data: Handle, len: i16, n: *mut i16) -> i16;
    #[cfg_attr(windows, link_name = "SQLPrepareA")]
    fn SQLPrepare(h: Handle, text: *const u8, n: i32) -> i16;
    fn SQLNumParams(h: Handle, n: *mut i16) -> i16;
    fn SQLBindParameter(
        h: Handle,
        i: u16,
        io: i16,
        t: i16,
        sql: i16,
        size: usize,
        scale: i16,
        data: Handle,
        len: isize,
        ind: *mut isize,
    ) -> i16;
    fn SQLExecute(h: Handle) -> i16;
    fn SQLNumResultCols(h: Handle, n: *mut i16) -> i16;
    fn SQLFetch(h: Handle) -> i16;
    fn SQLGetData(h: Handle, i: u16, t: i16, data: Handle, len: isize, n: *mut isize) -> i16;
    fn SQLRowCount(h: Handle, n: *mut isize) -> i16;
}
struct Owned(i16, Handle);
impl Owned {
    fn new(kind: i16, parent: Handle) -> Result<Self, String> {
        let mut handle = ptr::null_mut();
        // SAFETY: parent is live during allocation and out points to local storage.
        ok(
            unsafe { SQLAllocHandle(kind, parent, &mut handle) },
            "allocate",
        )?;
        Ok(Self(kind, handle))
    }
}
impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: each allocated handle has one owner, dropped in reverse order.
        unsafe {
            if self.0 == 2 {
                SQLDisconnect(self.1);
            }
            SQLFreeHandle(self.0, self.1);
        }
    }
}
fn ok(code: i16, stage: &str) -> Result<(), String> {
    if matches!(code, 0 | 1) {
        Ok(())
    } else {
        Err(format!("ODBC {stage} failed ({code})"))
    }
}
fn setting(name: &str) -> Result<CString, String> {
    CString::new(env::var(name).map_err(|_| format!("set {name}"))?)
        .map_err(|_| format!("invalid {name}"))
}
pub fn query(engine: &str, sql: &str, params: &[Value]) -> Result<Value, String> {
    if !matches!(engine, "postgres" | "mysql") {
        return Err("expected postgres or mysql".into());
    }
    let dsn = setting(if engine == "postgres" {
        "NEXA_POSTGRES_DSN"
    } else {
        "NEXA_MYSQL_DSN"
    })?;
    let user = setting("NEXA_DB_USER")?;
    let pass = setting("NEXA_DB_PASSWORD")?;
    let text = CString::new(sql).map_err(|_| "invalid SQL")?;
    let mut args = Vec::new();
    let mut lengths = Vec::new();
    for v in params {
        let s = match v {
            Value::Null => String::new(),
            Value::String(s) => s.clone(),
            Value::Number(_) | Value::Bool(_) => v.to_string(),
            _ => return Err("only scalar SQL parameters supported".into()),
        };
        lengths.push(if v.is_null() {
            -1isize
        } else {
            s.len() as isize
        });
        args.push(CString::new(s).map_err(|_| "invalid text parameter")?);
    }
    let environment = Owned::new(1, ptr::null_mut())?;
    // SAFETY: ODBC 3 handles remain live until their children drop. Input
    // buffers and indicators are allocated before the statement and never
    // resized while bound. SQL_NTS is used only with CString arguments.
    unsafe {
        ok(
            SQLSetEnvAttr(environment.1, 200, 3usize as Handle, 0),
            "version",
        )?;
        let conn = Owned::new(2, environment.1)?;
        ok(
            SQLConnect(
                conn.1,
                dsn.as_ptr().cast(),
                -3,
                user.as_ptr().cast(),
                -3,
                pass.as_ptr().cast(),
                -3,
            ),
            "connect",
        )?;
        let mut name = [0u8; 128];
        let mut len = 0;
        ok(
            SQLGetInfo(conn.1, 17, name.as_mut_ptr().cast(), 128, &mut len),
            "identify",
        )?;
        let db = String::from_utf8_lossy(&name).to_ascii_lowercase();
        if !(db.contains(engine) || (engine == "mysql" && db.contains("mariadb"))) {
            return Err("DSN database type mismatch".into());
        }
        let stmt = Owned::new(3, conn.1)?;
        ok(SQLPrepare(stmt.1, text.as_ptr().cast(), -3), "prepare")?;
        let mut count = 0;
        ok(SQLNumParams(stmt.1, &mut count), "parameter count")?;
        if count as usize != args.len() {
            return Err("wrong parameter count".into());
        }
        for (i, arg) in args.iter().enumerate() {
            let size = arg.as_bytes().len();
            ok(
                SQLBindParameter(
                    stmt.1,
                    (i + 1) as u16,
                    1,
                    1,
                    12,
                    size.max(1),
                    0,
                    arg.as_ptr().cast_mut().cast(),
                    (size + 1) as isize,
                    &mut lengths[i],
                ),
                "bind",
            )?;
        }
        let rc = SQLExecute(stmt.1);
        if rc != 100 {
            ok(rc, "execute")?;
        }
        let mut cols = 0;
        ok(SQLNumResultCols(stmt.1, &mut cols), "columns")?;
        let mut changes = 0;
        if cols == 0 {
            ok(SQLRowCount(stmt.1, &mut changes), "row count")?;
        }
        let mut rows = Vec::new();
        let mut buf = vec![0u8; 65536];
        let mut remaining = 8 * 1024 * 1024usize;
        if cols > 0 {
            loop {
                let status = SQLFetch(stmt.1);
                if status == 100 {
                    break;
                }
                ok(status, "fetch")?;
                if rows.len() >= 10000 {
                    return Err("too many rows".into());
                }
                let mut row = Vec::new();
                for i in 1..=cols {
                    let mut size = 0isize;
                    let rc = SQLGetData(
                        stmt.1,
                        i as u16,
                        1,
                        buf.as_mut_ptr().cast(),
                        buf.len() as isize,
                        &mut size,
                    );
                    if rc != 0 || size < -1 || size >= buf.len() as isize {
                        return Err("ODBC conversion failed or field truncated".into());
                    }
                    remaining = remaining
                        .checked_sub(32 + size.max(0) as usize)
                        .ok_or("result too large")?;
                    row.push(if size == -1 {
                        Value::Null
                    } else {
                        Value::String(
                            std::str::from_utf8(&buf[..size as usize])
                                .map_err(|_| "expected UTF-8 driver output")?
                                .to_owned(),
                        )
                    });
                }
                rows.push(Value::Array(row));
            }
        }
        Ok(json!({"columns":cols,"rows":rows,"changes":changes}))
    }
}
