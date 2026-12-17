// 260: Reading rows and columns
//
// Each time sqlite3_step answers SQLITE_ROW, the statement holds one row.
// sqlite3_column_count says how many columns it has, sqlite3_column_name
// names them, and sqlite3_column_type says what kind of value each one holds
// in this row: SQLite stores a type per value, not per column. Then
// sqlite3_column_int64, _double or _text reads it.
//
// A Rust enum with one variant per SQLite type is a natural fit.
//
// Run: ./run 260

#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::{CStr, CString, c_char, c_int};

    #[repr(C)]
    pub struct Sqlite3 {
        _private: [u8; 0],
    }
    #[repr(C)]
    pub struct Stmt {
        _private: [u8; 0],
    }

    #[link(name = "sqlite3")]
    unsafe extern "C" {
        unsafe fn sqlite3_open(filename: *const c_char, db: *mut *mut Sqlite3) -> c_int;
        unsafe fn sqlite3_close(db: *mut Sqlite3) -> c_int;
        // No callback here, so its exact type does not matter: always None.
        unsafe fn sqlite3_exec(db: *mut Sqlite3, sql: *const c_char, callback: Option<extern "C" fn()>, data: *mut u8, error: *mut *mut c_char) -> c_int;
        unsafe fn sqlite3_prepare_v2(db: *mut Sqlite3, sql: *const c_char, length: c_int, statement: *mut *mut Stmt, tail: *mut *const c_char) -> c_int;
        unsafe fn sqlite3_step(statement: *mut Stmt) -> c_int;
        unsafe fn sqlite3_finalize(statement: *mut Stmt) -> c_int;
        unsafe fn sqlite3_column_count(statement: *mut Stmt) -> c_int;
        unsafe fn sqlite3_column_name(statement: *mut Stmt, column: c_int) -> *const c_char;
        unsafe fn sqlite3_column_type(statement: *mut Stmt, column: c_int) -> c_int;
        unsafe fn sqlite3_column_int64(statement: *mut Stmt, column: c_int) -> i64;
        unsafe fn sqlite3_column_double(statement: *mut Stmt, column: c_int) -> f64;
        unsafe fn sqlite3_column_text(statement: *mut Stmt, column: c_int) -> *const c_char;
    }

    const SQLITE_ROW: c_int = 100;
    const SQLITE_INTEGER: c_int = 1;
    const SQLITE_FLOAT: c_int = 2;
    const SQLITE_NULL: c_int = 5;

    #[derive(Debug)]
    #[allow(dead_code)] // the values are only printed
    enum Value {
        Integer(i64),
        Real(f64),
        Text(String),
        Null,
    }

    /// # Safety
    /// `statement` must have just answered SQLITE_ROW, and `column` must be
    /// less than its column count.
    unsafe fn read_value(statement: *mut Stmt, column: c_int) -> Value {
        // SAFETY: guaranteed by the caller.
        unsafe {
            match sqlite3_column_type(statement, column) {
                SQLITE_INTEGER => Value::Integer(sqlite3_column_int64(statement, column)),
                SQLITE_FLOAT => Value::Real(sqlite3_column_double(statement, column)),
                SQLITE_NULL => Value::Null,
                // Text, and blobs read as text, for simplicity.
                _ => Value::Text(CStr::from_ptr(sqlite3_column_text(statement, column)).to_string_lossy().into_owned()),
            }
        }
    }

    pub fn main() {
        let mut db = std::ptr::null_mut();
        let setup = c"CREATE TABLE things (name TEXT, weight REAL, count INTEGER);
            INSERT INTO things VALUES ('apple', 0.2, 6), ('anvil', 50, 1), ('mystery', NULL, 'many');";
        // SAFETY: valid C strings; db is a place for the handle.
        unsafe {
            sqlite3_open(c":memory:".as_ptr(), &mut db);
            sqlite3_exec(db, setup.as_ptr(), None, std::ptr::null_mut(), std::ptr::null_mut());
        }

        let sql = CString::new("SELECT name, weight, count, weight * count AS total FROM things").unwrap();
        let mut statement = std::ptr::null_mut();
        // SAFETY: db is open, and sql is a valid C string.
        unsafe { sqlite3_prepare_v2(db, sql.as_ptr(), -1, &mut statement, std::ptr::null_mut()) };

        // SAFETY: statement is prepared; columns are read only after
        // SQLITE_ROW, and below the column count.
        unsafe {
            let columns = sqlite3_column_count(statement);
            let names: Vec<String> = (0..columns).map(|i| CStr::from_ptr(sqlite3_column_name(statement, i)).to_string_lossy().into_owned()).collect();
            println!("{names:?}");
            while sqlite3_step(statement) == SQLITE_ROW {
                let row: Vec<Value> = (0..columns).map(|i| read_value(statement, i)).collect();
                println!("{row:?}");
            }
            sqlite3_finalize(statement);
            sqlite3_close(db);
        }
    }
}

#[cfg(target_os = "macos")]
fn main() {
    mac::main();
}

#[cfg(not(target_os = "macos"))]
fn main() {
    println!("This lesson needs macOS.");
}

// TRY IT: add a Value::Blob(Vec<u8>) variant, read with sqlite3_column_blob
// and sqlite3_column_bytes, and insert one with X'CAFE'.
