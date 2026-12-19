// 259: Prepared statements and parameters
//
// Building SQL by pasting values into text is dangerous: a name such as
// "x'); DROP TABLE pets; --" becomes part of the SQL (SQL injection). The
// safe way is a prepared statement: compile the SQL once, with ? where
// values go, then bind values to the ?s and run it with step, as often as
// you like.
//
// The pieces: sqlite3_prepare_v2 compiles, sqlite3_bind_* sets parameters
// (counted from 1), sqlite3_step runs until SQLITE_DONE, sqlite3_reset
// allows running it again, and sqlite3_finalize frees it.
//
// Run: ./run 259

#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::{CString, c_char, c_int};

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
        unsafe fn sqlite3_prepare_v2(db: *mut Sqlite3, sql: *const c_char, length: c_int, statement: *mut *mut Stmt, tail: *mut *const c_char) -> c_int;
        // The last parameter is really a function pointer; -1 is the special
        // value SQLITE_TRANSIENT, "make your own copy of the text".
        unsafe fn sqlite3_bind_text(statement: *mut Stmt, index: c_int, text: *const c_char, length: c_int, destructor: isize) -> c_int;
        unsafe fn sqlite3_bind_int64(statement: *mut Stmt, index: c_int, value: i64) -> c_int;
        unsafe fn sqlite3_step(statement: *mut Stmt) -> c_int;
        unsafe fn sqlite3_reset(statement: *mut Stmt) -> c_int;
        unsafe fn sqlite3_finalize(statement: *mut Stmt) -> c_int;
        unsafe fn sqlite3_column_int64(statement: *mut Stmt, column: c_int) -> i64;
        unsafe fn sqlite3_changes(db: *mut Sqlite3) -> c_int;
    }

    const SQLITE_ROW: c_int = 100;
    const SQLITE_DONE: c_int = 101;
    const SQLITE_TRANSIENT: isize = -1;

    fn prepare(db: *mut Sqlite3, sql: &str) -> *mut Stmt {
        let sql = CString::new(sql).unwrap();
        let mut statement = std::ptr::null_mut();
        // SAFETY: db is open; -1 means "up to the zero byte".
        let code = unsafe { sqlite3_prepare_v2(db, sql.as_ptr(), -1, &mut statement, std::ptr::null_mut()) };
        assert_eq!(code, 0, "bad SQL: {sql:?}");
        statement
    }

    pub fn main() {
        let mut db = std::ptr::null_mut();
        // SAFETY: valid C string, and a place for the handle.
        unsafe { sqlite3_open(c":memory:".as_ptr(), &mut db) };

        let create = prepare(db, "CREATE TABLE pets (name TEXT, age INTEGER)");
        // SAFETY: create is a prepared statement; finalize frees it.
        unsafe {
            assert_eq!(sqlite3_step(create), SQLITE_DONE);
            sqlite3_finalize(create);
        }

        // One statement, run once per pet.
        let insert = prepare(db, "INSERT INTO pets (name, age) VALUES (?, ?)");
        for (name, age) in [("Rex", 3), ("Tom", 7), ("x'); DROP TABLE pets; --", 1)] {
            let name = CString::new(name).unwrap();
            // SAFETY: insert is prepared and has two parameters; SQLite
            // copies the text (TRANSIENT), so `name` may go away after.
            unsafe {
                sqlite3_bind_text(insert, 1, name.as_ptr(), -1, SQLITE_TRANSIENT);
                sqlite3_bind_int64(insert, 2, age);
                assert_eq!(sqlite3_step(insert), SQLITE_DONE);
                println!("inserted {name:?}: {} row", sqlite3_changes(db));
                sqlite3_reset(insert); // ready to run again
            }
        }
        // SAFETY: not used after this.
        unsafe { sqlite3_finalize(insert) };

        // The dangerous name was stored as a name; the table is still there.
        let count = prepare(db, "SELECT count(*), sum(age) FROM pets WHERE age >= ?");
        // SAFETY: count is prepared, with one parameter; the columns exist
        // while step answers SQLITE_ROW.
        unsafe {
            sqlite3_bind_int64(count, 1, 2);
            assert_eq!(sqlite3_step(count), SQLITE_ROW);
            println!("{} pets aged 2 or more, {} years in all", sqlite3_column_int64(count, 0), sqlite3_column_int64(count, 1));
            assert_eq!(sqlite3_step(count), SQLITE_DONE);
            sqlite3_finalize(count);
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

// TRY IT: use named parameters, such as :name and :age, with
// sqlite3_bind_parameter_index to find their numbers.
