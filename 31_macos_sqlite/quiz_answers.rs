// Worked answers for quiz 31: SQLite
//
// There is often more than one good answer. If the tests pass, yours is fine.
// These answers share a few helpers, at the end of the file.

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
    // SAFETY: sqlite3_libversion returns a static C string.
    unsafe { CStr::from_ptr(sqlite3_libversion()) }.to_string_lossy().into_owned()
}

impl Db {
    // 2. SQLite's message about the last thing that went wrong on this
    // connection. (Lesson 257)
    fn last_error(&self) -> String {
        // SAFETY: the handle is open; the message is copied at once.
        unsafe { CStr::from_ptr(sqlite3_errmsg(self.handle)) }.to_string_lossy().into_owned()
    }

    // 3. Run SQL with sqlite3_exec. On error, answer SQLite's message, and
    // free it the right way. (Lesson 258)
    fn exec(&self, sql: &str) -> Result<(), String> {
        let sql = CString::new(sql).map_err(|error| error.to_string())?;
        let mut error = std::ptr::null_mut();
        // SAFETY: the handle is open, and sql is a valid C string.
        let code = unsafe { sqlite3_exec(self.handle, sql.as_ptr(), None, std::ptr::null_mut(), &mut error) };
        if code == SQLITE_OK {
            return Ok(());
        }
        // SAFETY: on failure, error is a message that SQLite allocated.
        let message = unsafe { CStr::from_ptr(error) }.to_string_lossy().into_owned();
        // SAFETY: SQLite allocated it, so sqlite3_free frees it.
        unsafe { sqlite3_free(error.cast()) };
        Err(message)
    }

    // 4. The number of rows in a table. A table name cannot be a ? parameter,
    // so it must go into the SQL text: answer Err("bad table name") unless it
    // is made only of ASCII letters, digits and _. (Lessons 259 and 260)
    fn count_rows(&self, table: &str) -> Result<i64, String> {
        if table.is_empty() || !table.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return Err("bad table name".to_string());
        }
        let rows = self.query(&format!("SELECT count(*) FROM {table}"), &[])?;
        Ok(rows[0][0].parse().unwrap())
    }

    // 5. Insert a row into `people (name TEXT, age INTEGER)` with a prepared
    // statement, and answer its rowid (sqlite3_last_insert_rowid). (Lesson
    // 259)
    fn insert_person(&self, name: &str, age: i64) -> Result<i64, String> {
        let statement = self.prepare("INSERT INTO people (name, age) VALUES (?, ?)")?;
        let name = CString::new(name).map_err(|error| error.to_string())?;
        // SAFETY: the statement is prepared with two parameters; SQLite
        // copies the text.
        let code = unsafe {
            sqlite3_bind_text(statement.0, 1, name.as_ptr(), -1, SQLITE_TRANSIENT);
            sqlite3_bind_int64(statement.0, 2, age);
            sqlite3_step(statement.0)
        };
        if code != SQLITE_DONE {
            return Err(self.last_error());
        }
        // SAFETY: the handle is open.
        Ok(unsafe { sqlite3_last_insert_rowid(self.handle) })
    }

    // 6. The names of the people older than `age`, sorted by name. (Lessons
    // 259 and 260)
    fn names_older_than(&self, age: i64) -> Result<Vec<String>, String> {
        let statement = self.prepare("SELECT name FROM people WHERE age > ? ORDER BY name")?;
        // SAFETY: the statement is prepared with one parameter.
        unsafe { sqlite3_bind_int64(statement.0, 1, age) };
        let rows = self.rows(&statement)?;
        Ok(rows.into_iter().map(|mut row| row.remove(0)).collect())
    }

    // 7. The types of the values in the first row that `sql` answers:
    // "integer", "real", "text", "blob" or "null" (SQLite numbers them 1 to
    // 5). No rows: an empty list. (Lesson 260)
    fn first_row_types(&self, sql: &str) -> Result<Vec<&'static str>, String> {
        let statement = self.prepare(sql)?;
        // SAFETY: the statement is prepared; columns are read only after
        // SQLITE_ROW, and below the column count.
        unsafe {
            match sqlite3_step(statement.0) {
                SQLITE_ROW => Ok((0..sqlite3_column_count(statement.0))
                    .map(|i| match sqlite3_column_type(statement.0, i) {
                        1 => "integer",
                        2 => "real",
                        3 => "text",
                        4 => "blob",
                        _ => "null",
                    })
                    .collect()),
                SQLITE_DONE => Ok(Vec::new()),
                _ => Err(self.last_error()),
            }
        }
    }

    // 8. Move `amount` from one row of `accounts (name TEXT, balance
    // INTEGER)` to another, in a transaction. If either account does not
    // exist, or `from` would go below zero, change nothing and answer an
    // Err. (Lesson 261)
    fn transfer(&self, from: &str, to: &str, amount: i64) -> Result<(), String> {
        self.exec("BEGIN")?;
        let result = self.transfer_steps(from, to, amount);
        // Whatever happened, end the transaction.
        match result {
            Ok(()) => self.exec("COMMIT"),
            Err(error) => {
                self.exec("ROLLBACK")?;
                Err(error)
            }
        }
    }
}

// Helpers for the answers above.

// A prepared statement that is finalized when dropped.
struct Prepared(*mut Stmt);

impl Drop for Prepared {
    fn drop(&mut self) {
        // SAFETY: prepared, and never used again.
        unsafe { sqlite3_finalize(self.0) };
    }
}

impl Db {
    fn prepare(&self, sql: &str) -> Result<Prepared, String> {
        let sql = CString::new(sql).map_err(|error| error.to_string())?;
        let mut statement = std::ptr::null_mut();
        // SAFETY: the handle is open, and sql is a valid C string.
        let code = unsafe { sqlite3_prepare_v2(self.handle, sql.as_ptr(), -1, &mut statement, std::ptr::null_mut()) };
        if code != SQLITE_OK {
            return Err(self.last_error());
        }
        Ok(Prepared(statement))
    }

    // Runs a prepared (and bound) statement, and answers every row as text.
    fn rows(&self, statement: &Prepared) -> Result<Vec<Vec<String>>, String> {
        let mut rows = Vec::new();
        loop {
            // SAFETY: the statement is prepared; columns are read only after
            // SQLITE_ROW, below the column count, and NULL text is checked.
            unsafe {
                match sqlite3_step(statement.0) {
                    SQLITE_ROW => rows.push(
                        (0..sqlite3_column_count(statement.0))
                            .map(|i| {
                                let text = sqlite3_column_text(statement.0, i);
                                if text.is_null() { String::new() } else { CStr::from_ptr(text).to_string_lossy().into_owned() }
                            })
                            .collect(),
                    ),
                    SQLITE_DONE => return Ok(rows),
                    _ => return Err(self.last_error()),
                }
            }
        }
    }

    fn query(&self, sql: &str, numbers: &[i64]) -> Result<Vec<Vec<String>>, String> {
        let statement = self.prepare(sql)?;
        for (i, n) in numbers.iter().enumerate() {
            // SAFETY: the statement is prepared; SQLite checks the index.
            unsafe { sqlite3_bind_int64(statement.0, i as c_int + 1, *n) };
        }
        self.rows(&statement)
    }

    // Runs one UPDATE with a name and a number, and answers how many rows
    // it changed.
    fn update(&self, sql: &str, number: i64, name: &str) -> Result<usize, String> {
        let statement = self.prepare(sql)?;
        let name = CString::new(name).map_err(|error| error.to_string())?;
        // SAFETY: two parameters; SQLite copies the text.
        let code = unsafe {
            sqlite3_bind_int64(statement.0, 1, number);
            sqlite3_bind_text(statement.0, 2, name.as_ptr(), -1, SQLITE_TRANSIENT);
            sqlite3_step(statement.0)
        };
        if code != SQLITE_DONE {
            return Err(self.last_error());
        }
        // SAFETY: the handle is open.
        Ok(unsafe { sqlite3_changes(self.handle) } as usize)
    }

    // The part of transfer that runs inside the transaction.
    fn transfer_steps(&self, from: &str, to: &str, amount: i64) -> Result<(), String> {
        let taken = self.update("UPDATE accounts SET balance = balance - ?1 WHERE name = ?2 AND balance >= ?1", amount, from)?;
        if taken != 1 {
            return Err(format!("{from} does not exist or has too little"));
        }
        if self.update("UPDATE accounts SET balance = balance + ? WHERE name = ?", amount, to)? != 1 {
            return Err(format!("{to} does not exist"));
        }
        Ok(())
    }
}
