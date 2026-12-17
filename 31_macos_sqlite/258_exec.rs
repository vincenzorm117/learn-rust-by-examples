// 258: Running SQL with sqlite3_exec
//
// sqlite3_exec runs one or more SQL statements given as text. For SELECT, it
// calls a function of yours once per row, with the values as C strings: a
// callback. C calls Rust here, so the callback must be an `extern "C" fn`
// (lesson 206), and the `void *` argument carries a pointer to your own data.
//
// On error, exec allocates the message with SQLite's allocator, so it must be
// freed with sqlite3_free, not by Rust.
//
// Run: ./run 258

#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::{CStr, CString, c_char, c_int, c_void};

    #[repr(C)]
    pub struct Sqlite3 {
        _private: [u8; 0],
    }

    type Callback = extern "C" fn(*mut c_void, c_int, *mut *mut c_char, *mut *mut c_char) -> c_int;

    #[link(name = "sqlite3")]
    unsafe extern "C" {
        unsafe fn sqlite3_open(filename: *const c_char, db: *mut *mut Sqlite3) -> c_int;
        unsafe fn sqlite3_close(db: *mut Sqlite3) -> c_int;
        unsafe fn sqlite3_exec(db: *mut Sqlite3, sql: *const c_char, callback: Option<Callback>, data: *mut c_void, error: *mut *mut c_char) -> c_int;
        unsafe fn sqlite3_free(pointer: *mut c_void);
    }

    // Called by SQLite for each row. `data` is the Vec we passed in.
    extern "C" fn collect_row(data: *mut c_void, columns: c_int, values: *mut *mut c_char, _names: *mut *mut c_char) -> c_int {
        // SAFETY: we passed a &mut Vec<String> as data, and it outlives exec.
        let rows = unsafe { &mut *data.cast::<Vec<String>>() };
        let mut row = Vec::new();
        for i in 0..columns as usize {
            // SAFETY: SQLite passes `columns` values; NULL values are null.
            let value = unsafe { *values.add(i) };
            row.push(if value.is_null() {
                "NULL".to_string()
            } else {
                // SAFETY: a non-null value is a valid C string.
                unsafe { CStr::from_ptr(value) }.to_string_lossy().into_owned()
            });
        }
        rows.push(row.join(" | "));
        0 // anything else stops the query
    }

    fn exec(db: *mut Sqlite3, sql: &str, rows: Option<&mut Vec<String>>) -> Result<(), String> {
        let sql = CString::new(sql).unwrap();
        let (callback, data): (Option<Callback>, *mut c_void) = match rows {
            Some(rows) => (Some(collect_row), (rows as *mut Vec<String>).cast()),
            None => (None, std::ptr::null_mut()),
        };
        let mut error = std::ptr::null_mut();
        // SAFETY: db is open, sql is a valid C string, and data is what
        // collect_row expects.
        let code = unsafe { sqlite3_exec(db, sql.as_ptr(), callback, data, &mut error) };
        if code == 0 {
            return Ok(());
        }
        // SAFETY: on failure, error points to a message from SQLite.
        let message = unsafe { CStr::from_ptr(error) }.to_string_lossy().into_owned();
        // SAFETY: SQLite allocated it, so SQLite frees it.
        unsafe { sqlite3_free(error.cast()) };
        Err(message)
    }

    pub fn main() {
        let mut db = std::ptr::null_mut();
        // SAFETY: valid C string, and a place for the handle.
        unsafe { sqlite3_open(c":memory:".as_ptr(), &mut db) };

        exec(
            db,
            "CREATE TABLE pets (name TEXT, kind TEXT, age INTEGER);
             INSERT INTO pets VALUES ('Rex', 'dog', 3), ('Tom', 'cat', 7), ('Nemo', 'fish', NULL);",
            None,
        )
        .unwrap();

        let mut rows = Vec::new();
        exec(db, "SELECT name, kind, age FROM pets ORDER BY name", Some(&mut rows)).unwrap();
        for row in &rows {
            println!("{row}");
        }

        let mut rows = Vec::new();
        exec(db, "SELECT kind, count(*) FROM pets GROUP BY kind HAVING count(*) > 0", Some(&mut rows)).unwrap();
        println!("{rows:?}");

        println!("{:?}", exec(db, "SELECT * FROM owners", None));
        println!("{:?}", exec(db, "SELEKT 1", None));

        // SAFETY: db is open, and not used after this.
        unsafe { sqlite3_close(db) };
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

// TRY IT: make collect_row return 1 after the first row, and see what exec
// answers.
