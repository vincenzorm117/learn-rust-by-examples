// Quiz 31: SQLite (lessons 257-261)
//
// Replace each todo!() with your own code, then run: ./quiz 31
// Check just one challenge, such as number 3: ./quiz 31 3
// Worked answers: quiz_answers.rs, next to this file
//
// This quiz needs macOS: on other systems it has no tests. Feel free to add
// helper functions or a Statement type of your own. Write a // SAFETY:
// comment next to every unsafe block.

#![cfg(target_os = "macos")]
#![allow(unused)]

use std::ffi::{CStr, CString, c_char, c_int, c_void};

// Everything you need from SQLite, declared for you, as in the lessons.
#[repr(C)]
struct Sqlite3 {
    _private: [u8; 0],
}
#[repr(C)]
struct Stmt {
    _private: [u8; 0],
}

type Callback = extern "C" fn(*mut c_void, c_int, *mut *mut c_char, *mut *mut c_char) -> c_int;

#[link(name = "sqlite3")]
unsafe extern "C" {
    fn sqlite3_libversion() -> *const c_char;
    fn sqlite3_open(filename: *const c_char, db: *mut *mut Sqlite3) -> c_int;
    fn sqlite3_close(db: *mut Sqlite3) -> c_int;
    fn sqlite3_errmsg(db: *mut Sqlite3) -> *const c_char;
    fn sqlite3_exec(db: *mut Sqlite3, sql: *const c_char, callback: Option<Callback>, data: *mut c_void, error: *mut *mut c_char) -> c_int;
    fn sqlite3_free(pointer: *mut c_void);
    fn sqlite3_last_insert_rowid(db: *mut Sqlite3) -> i64;
    fn sqlite3_changes(db: *mut Sqlite3) -> c_int;
    fn sqlite3_prepare_v2(db: *mut Sqlite3, sql: *const c_char, length: c_int, statement: *mut *mut Stmt, tail: *mut *const c_char) -> c_int;
    fn sqlite3_bind_text(statement: *mut Stmt, index: c_int, text: *const c_char, length: c_int, destructor: isize) -> c_int;
    fn sqlite3_bind_int64(statement: *mut Stmt, index: c_int, value: i64) -> c_int;
    fn sqlite3_step(statement: *mut Stmt) -> c_int;
    fn sqlite3_finalize(statement: *mut Stmt) -> c_int;
    fn sqlite3_column_count(statement: *mut Stmt) -> c_int;
    fn sqlite3_column_type(statement: *mut Stmt, column: c_int) -> c_int;
    fn sqlite3_column_int64(statement: *mut Stmt, column: c_int) -> i64;
    fn sqlite3_column_text(statement: *mut Stmt, column: c_int) -> *const c_char;
}

const SQLITE_OK: c_int = 0;
const SQLITE_ROW: c_int = 100;
const SQLITE_DONE: c_int = 101;
const SQLITE_TRANSIENT: isize = -1;

// A connection, opened and closed for you.
struct Db {
    handle: *mut Sqlite3,
}

impl Db {
    fn open(path: &str) -> Result<Db, String> {
        let path = CString::new(path).map_err(|error| error.to_string())?;
        let mut handle = std::ptr::null_mut();
        // SAFETY: valid C string, and a place for the handle.
        let code = unsafe { sqlite3_open(path.as_ptr(), &mut handle) };
        let db = Db { handle };
        if code == SQLITE_OK { Ok(db) } else { Err(db.last_error()) }
    }
}

impl Drop for Db {
    fn drop(&mut self) {
        // SAFETY: open, and never used again.
        unsafe { sqlite3_close(self.handle) };
    }
}

// 1. The version of the SQLite library, such as "3.51.0". (Lesson 257)
fn sqlite_version() -> String {
    todo!()
}

impl Db {
    // 2. SQLite's message about the last thing that went wrong on this
    // connection. (Lesson 257)
    fn last_error(&self) -> String {
        todo!()
    }

    // 3. Run SQL with sqlite3_exec. On error, answer SQLite's message, and
    // free it the right way. (Lesson 258)
    fn exec(&self, sql: &str) -> Result<(), String> {
        todo!()
    }

    // 4. The number of rows in a table. A table name cannot be a ? parameter,
    // so it must go into the SQL text: answer Err("bad table name") unless it
    // is made only of ASCII letters, digits and _. (Lessons 259 and 260)
    fn count_rows(&self, table: &str) -> Result<i64, String> {
        todo!()
    }

    // 5. Insert a row into `people (name TEXT, age INTEGER)` with a prepared
    // statement, and answer its rowid (sqlite3_last_insert_rowid). (Lesson
    // 259)
    fn insert_person(&self, name: &str, age: i64) -> Result<i64, String> {
        todo!()
    }

    // 6. The names of the people older than `age`, sorted by name. (Lessons
    // 259 and 260)
    fn names_older_than(&self, age: i64) -> Result<Vec<String>, String> {
        todo!()
    }

    // 7. The types of the values in the first row that `sql` answers:
    // "integer", "real", "text", "blob" or "null" (SQLite numbers them 1 to
    // 5). No rows: an empty list. (Lesson 260)
    fn first_row_types(&self, sql: &str) -> Result<Vec<&'static str>, String> {
        todo!()
    }

    // 8. Move `amount` from one row of `accounts (name TEXT, balance
    // INTEGER)` to another, in a transaction. If either account does not
    // exist, or `from` would go below zero, change nothing and answer an
    // Err. (Lesson 261)
    fn transfer(&self, from: &str, to: &str, amount: i64) -> Result<(), String> {
        todo!()
    }
}

// ---------------------------------------------------------------------------
// The tests that check your answers. There is nothing to change below.
// ---------------------------------------------------------------------------

// Runs SQL for a test, without using your answers.
fn setup(sql: &str) -> Db {
    let db = Db::open(":memory:").unwrap();
    let sql = CString::new(sql).unwrap();
    let code = unsafe { sqlite3_exec(db.handle, sql.as_ptr(), None, std::ptr::null_mut(), std::ptr::null_mut()) };
    assert_eq!(code, SQLITE_OK, "the test's own SQL failed");
    db
}

fn people() -> Db {
    setup("CREATE TABLE people (name TEXT, age INTEGER); INSERT INTO people VALUES ('Linus', 55), ('Ada', 36), ('Grace', 85), ('Tim', 12);")
}

#[test]
fn c01_sqlite_version() {
    let version = sqlite_version();
    assert!(version.starts_with("3."), "{version}");
    let parts: Vec<&str> = version.split('.').collect();
    assert!(parts.len() >= 3 && parts.iter().all(|part| part.parse::<u32>().is_ok()), "{version}");
}

#[test]
fn c02_last_error() {
    let db = setup("SELECT 1");
    let sql = c"SELECT * FROM missing";
    unsafe { sqlite3_exec(db.handle, sql.as_ptr(), None, std::ptr::null_mut(), std::ptr::null_mut()) };
    assert_eq!(db.last_error(), "no such table: missing");
    let error = Db::open("/no/such/folder/x.db").err().unwrap();
    assert_eq!(error, "unable to open database file");
}

#[test]
fn c03_exec() {
    let db = setup("SELECT 1");
    db.exec("CREATE TABLE t (x INTEGER); INSERT INTO t VALUES (1), (2);").unwrap();
    assert_eq!(db.exec("INSERT INTO nowhere VALUES (1)"), Err("no such table: nowhere".to_string()));
    assert_eq!(db.exec("NONSENSE"), Err("near \"NONSENSE\": syntax error".to_string()));
}

#[test]
fn c04_count_rows() {
    let db = people();
    assert_eq!(db.count_rows("people"), Ok(4));
    assert_eq!(db.count_rows("people; DROP TABLE people"), Err("bad table name".to_string()));
    assert_eq!(db.count_rows(""), Err("bad table name".to_string()));
    assert_eq!(db.count_rows("ghosts"), Err("no such table: ghosts".to_string()));
    assert_eq!(db.count_rows("people"), Ok(4));
}

#[test]
fn c05_insert_person() {
    let db = setup("CREATE TABLE people (name TEXT, age INTEGER)");
    assert_eq!(db.insert_person("Ada", 36), Ok(1));
    let tricky = "Bobby'); DROP TABLE people; --";
    assert_eq!(db.insert_person(tricky, 10), Ok(2));
    let mut statement = std::ptr::null_mut();
    unsafe {
        sqlite3_prepare_v2(db.handle, c"SELECT name FROM people WHERE rowid = 2".as_ptr(), -1, &mut statement, std::ptr::null_mut());
        assert_eq!(sqlite3_step(statement), SQLITE_ROW);
        assert_eq!(CStr::from_ptr(sqlite3_column_text(statement, 0)).to_str().unwrap(), tricky);
        sqlite3_finalize(statement);
    }
    let empty = setup("SELECT 1");
    assert_eq!(empty.insert_person("Ada", 36), Err("no such table: people".to_string()));
}

#[test]
fn c06_names_older_than() {
    let db = people();
    assert_eq!(db.names_older_than(40).unwrap(), ["Grace", "Linus"]);
    assert_eq!(db.names_older_than(0).unwrap(), ["Ada", "Grace", "Linus", "Tim"]);
    assert!(db.names_older_than(100).unwrap().is_empty());
}

#[test]
fn c07_first_row_types() {
    let db = setup("SELECT 1");
    assert_eq!(db.first_row_types("SELECT 1, 2.5, 'x', x'00', NULL").unwrap(), ["integer", "real", "text", "blob", "null"]);
    assert!(db.first_row_types("SELECT 1 WHERE 0").unwrap().is_empty());
    assert!(db.first_row_types("SELEKT").is_err());
}

#[test]
fn c08_transfer() {
    let db = setup("CREATE TABLE accounts (name TEXT, balance INTEGER); INSERT INTO accounts VALUES ('ana', 100), ('bo', 20);");
    let balances = |db: &Db| -> Vec<i64> {
        let mut statement = std::ptr::null_mut();
        let mut found = Vec::new();
        unsafe {
            sqlite3_prepare_v2(db.handle, c"SELECT balance FROM accounts ORDER BY name".as_ptr(), -1, &mut statement, std::ptr::null_mut());
            while sqlite3_step(statement) == SQLITE_ROW {
                found.push(sqlite3_column_int64(statement, 0));
            }
            sqlite3_finalize(statement);
        }
        found
    };
    assert!(db.transfer("ana", "bo", 30).is_ok());
    assert_eq!(balances(&db), [70, 50]);
    assert!(db.transfer("bo", "ana", 51).is_err());
    assert_eq!(balances(&db), [70, 50]);
    assert!(db.transfer("ana", "nobody", 10).is_err());
    assert_eq!(balances(&db), [70, 50]);
    assert!(db.transfer("nobody", "ana", 10).is_err());
    assert_eq!(balances(&db), [70, 50]);
    assert!(db.transfer("bo", "ana", 50).is_ok());
    assert_eq!(balances(&db), [120, 0]);
}
