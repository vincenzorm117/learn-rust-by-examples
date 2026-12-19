// 261: A safe Rust interface to SQLite
//
// The previous lessons were unsafe from top to bottom. Real projects put all
// of that in one place: a few types whose methods are safe to call, because
// they check every rule themselves (lesson 205). Crates such as rusqlite do
// exactly this. Here:
//
// - Database owns the connection and closes it in Drop
// - Statement<'db> borrows the Database, so the compiler makes sure no
//   statement outlives its connection
// - every error becomes a Result with SQLite's message
// - values go in and come out as a Rust enum
//
// Run: ./run 261

#[cfg(target_os = "macos")]
mod sqlite {
    use std::ffi::{CStr, CString, c_char, c_int};

    #[repr(C)]
    struct Sqlite3 {
        _private: [u8; 0],
    }
    #[repr(C)]
    struct Stmt {
        _private: [u8; 0],
    }

    #[link(name = "sqlite3")]
    unsafe extern "C" {
        fn sqlite3_open(filename: *const c_char, db: *mut *mut Sqlite3) -> c_int;
        fn sqlite3_close(db: *mut Sqlite3) -> c_int;
        fn sqlite3_errmsg(db: *mut Sqlite3) -> *const c_char;
        fn sqlite3_changes(db: *mut Sqlite3) -> c_int;
        fn sqlite3_prepare_v2(db: *mut Sqlite3, sql: *const c_char, length: c_int, statement: *mut *mut Stmt, tail: *mut *const c_char) -> c_int;
        fn sqlite3_bind_text(statement: *mut Stmt, index: c_int, text: *const c_char, length: c_int, destructor: isize) -> c_int;
        fn sqlite3_bind_int64(statement: *mut Stmt, index: c_int, value: i64) -> c_int;
        fn sqlite3_bind_double(statement: *mut Stmt, index: c_int, value: f64) -> c_int;
        fn sqlite3_bind_null(statement: *mut Stmt, index: c_int) -> c_int;
        fn sqlite3_step(statement: *mut Stmt) -> c_int;
        fn sqlite3_finalize(statement: *mut Stmt) -> c_int;
        fn sqlite3_column_count(statement: *mut Stmt) -> c_int;
        fn sqlite3_column_type(statement: *mut Stmt, column: c_int) -> c_int;
        fn sqlite3_column_int64(statement: *mut Stmt, column: c_int) -> i64;
        fn sqlite3_column_double(statement: *mut Stmt, column: c_int) -> f64;
        fn sqlite3_column_text(statement: *mut Stmt, column: c_int) -> *const c_char;
    }

    #[derive(Debug, Clone, PartialEq)]
    pub enum Value {
        Integer(i64),
        Real(f64),
        Text(String),
        Null,
    }

    impl From<i64> for Value {
        fn from(n: i64) -> Value {
            Value::Integer(n)
        }
    }
    impl From<f64> for Value {
        fn from(x: f64) -> Value {
            Value::Real(x)
        }
    }
    impl From<&str> for Value {
        fn from(text: &str) -> Value {
            Value::Text(text.to_string())
        }
    }

    pub struct Database {
        handle: *mut Sqlite3,
    }

    pub struct Statement<'db> {
        handle: *mut Stmt,
        database: &'db Database,
    }

    impl Database {
        pub fn open(path: &str) -> Result<Database, String> {
            let path = CString::new(path).map_err(|error| error.to_string())?;
            let mut handle = std::ptr::null_mut();
            // SAFETY: valid C string, and a place for the handle.
            let code = unsafe { sqlite3_open(path.as_ptr(), &mut handle) };
            let database = Database { handle };
            if code == 0 { Ok(database) } else { Err(database.error()) }
        }

        fn error(&self) -> String {
            // SAFETY: the handle is open.
            unsafe { CStr::from_ptr(sqlite3_errmsg(self.handle)) }.to_string_lossy().into_owned()
        }

        pub fn prepare(&self, sql: &str) -> Result<Statement<'_>, String> {
            let sql = CString::new(sql).map_err(|error| error.to_string())?;
            let mut handle = std::ptr::null_mut();
            // SAFETY: the connection is open, and sql is a valid C string.
            let code = unsafe { sqlite3_prepare_v2(self.handle, sql.as_ptr(), -1, &mut handle, std::ptr::null_mut()) };
            if code != 0 {
                return Err(self.error());
            }
            Ok(Statement { handle, database: self })
        }

        /// Runs SQL that returns no rows, and answers how many rows changed.
        pub fn execute(&self, sql: &str, parameters: &[Value]) -> Result<usize, String> {
            self.prepare(sql)?.run(parameters)?;
            // SAFETY: the handle is open.
            Ok(unsafe { sqlite3_changes(self.handle) } as usize)
        }

        pub fn query(&self, sql: &str, parameters: &[Value]) -> Result<Vec<Vec<Value>>, String> {
            self.prepare(sql)?.run(parameters)
        }
    }

    impl Drop for Database {
        fn drop(&mut self) {
            // SAFETY: open, and never used again. Statements borrow the
            // Database, so they are all finalized by now.
            unsafe { sqlite3_close(self.handle) };
        }
    }

    impl Statement<'_> {
        /// Binds the parameters, runs the statement to the end, and answers
        /// the rows. Answers Err for a wrong number of parameters.
        pub fn run(&mut self, parameters: &[Value]) -> Result<Vec<Vec<Value>>, String> {
            for (i, value) in parameters.iter().enumerate() {
                let index = i as c_int + 1;
                // SAFETY: the statement is prepared; SQLite checks the index
                // and copies the text (-1 = SQLITE_TRANSIENT).
                let code = unsafe {
                    match value {
                        Value::Integer(n) => sqlite3_bind_int64(self.handle, index, *n),
                        Value::Real(x) => sqlite3_bind_double(self.handle, index, *x),
                        Value::Null => sqlite3_bind_null(self.handle, index),
                        Value::Text(text) => {
                            let text = CString::new(text.as_str()).map_err(|error| error.to_string())?;
                            sqlite3_bind_text(self.handle, index, text.as_ptr(), -1, -1)
                        }
                    }
                };
                if code != 0 {
                    return Err(format!("parameter {index}: {}", self.database.error()));
                }
            }

            let mut rows = Vec::new();
            loop {
                // SAFETY: the statement is prepared and bound.
                match unsafe { sqlite3_step(self.handle) } {
                    100 => rows.push(self.row()),
                    101 => return Ok(rows),
                    _ => return Err(self.database.error()),
                }
            }
        }

        fn row(&self) -> Vec<Value> {
            // SAFETY: called only right after step answered SQLITE_ROW, for
            // columns below the count.
            unsafe {
                (0..sqlite3_column_count(self.handle))
                    .map(|i| match sqlite3_column_type(self.handle, i) {
                        1 => Value::Integer(sqlite3_column_int64(self.handle, i)),
                        2 => Value::Real(sqlite3_column_double(self.handle, i)),
                        5 => Value::Null,
                        _ => Value::Text(CStr::from_ptr(sqlite3_column_text(self.handle, i)).to_string_lossy().into_owned()),
                    })
                    .collect()
            }
        }
    }

    impl Drop for Statement<'_> {
        fn drop(&mut self) {
            // SAFETY: prepared, and never used again.
            unsafe { sqlite3_finalize(self.handle) };
        }
    }
}

#[cfg(target_os = "macos")]
fn main() -> Result<(), String> {
    use sqlite::{Database, Value};

    // Not one `unsafe` from here on.
    let db = Database::open(":memory:")?;
    db.execute("CREATE TABLE books (title TEXT NOT NULL, year INTEGER, rating REAL)", &[])?;
    let books: [(&str, i64, f64); 3] = [("Dune", 1965, 4.5), ("Neuromancer", 1984, 4.1), ("Hyperion", 1989, 4.3)];
    for (title, year, rating) in books {
        db.execute("INSERT INTO books VALUES (?, ?, ?)", &[title.into(), year.into(), rating.into()])?;
    }

    for row in db.query("SELECT title, year FROM books WHERE year > ? ORDER BY year", &[1970.into()])? {
        println!("{row:?}");
    }
    println!("{:?}", db.query("SELECT avg(rating), max(year), NULL FROM books", &[])?);

    // Errors are ordinary Results.
    println!("{:?}", db.execute("INSERT INTO books (year) VALUES (?)", &[Value::Integer(2000)]));
    println!("{:?}", db.query("SELECT * FROM authors", &[]));
    println!("{:?}", db.query("SELECT ?", &["a".into(), "b".into()]));

    // A transaction: all or nothing.
    db.execute("BEGIN", &[])?;
    let changed = db.execute("DELETE FROM books", &[])?;
    println!("deleted {changed}, but then rolled back");
    db.execute("ROLLBACK", &[])?;
    println!("{:?}", db.query("SELECT count(*) FROM books", &[])?);

    let statement = db.prepare("SELECT 1")?;
    // drop(db); // ERROR E0505: cannot move out of `db` because it is borrowed
    drop(statement);
    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn main() {
    println!("This lesson needs macOS.");
}

// TRY IT: add `fn query_one(&self, sql, parameters) -> Result<Option<Vec<Value>>, String>`
// that answers just the first row.
