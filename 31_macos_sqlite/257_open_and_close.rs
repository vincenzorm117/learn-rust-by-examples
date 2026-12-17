// 257: SQLite: opening a database
//
// SQLite is a whole SQL database in a library, and macOS ships it as
// /usr/lib/libsqlite3.dylib. #[link(name = "sqlite3")] asks the linker for
// it. Its C interface is built around opaque handles: sqlite3_open gives you
// a pointer to a `sqlite3` whose insides you never see, and every other call
// takes that pointer. Wrapping the handle in a struct with Drop makes sure
// it is closed exactly once (lesson 173).
//
// Run: ./run 257

#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::{CStr, CString, c_char, c_int};

    // An opaque type: we only ever hold pointers to it.
    #[repr(C)]
    pub struct Sqlite3 {
        _private: [u8; 0],
    }

    #[link(name = "sqlite3")]
    unsafe extern "C" {
        safe fn sqlite3_libversion() -> *const c_char;
        unsafe fn sqlite3_open(filename: *const c_char, db: *mut *mut Sqlite3) -> c_int;
        unsafe fn sqlite3_close(db: *mut Sqlite3) -> c_int;
        unsafe fn sqlite3_errmsg(db: *mut Sqlite3) -> *const c_char;
    }

    const SQLITE_OK: c_int = 0;

    struct Database {
        handle: *mut Sqlite3,
    }

    impl Database {
        fn open(path: &str) -> Result<Database, String> {
            let path = CString::new(path).map_err(|error| error.to_string())?;
            let mut handle = std::ptr::null_mut();
            // SAFETY: path is a valid C string, and handle is a place for the
            // result.
            let code = unsafe { sqlite3_open(path.as_ptr(), &mut handle) };
            // Even on failure, SQLite usually gives a handle, which holds the
            // message and must still be closed.
            let database = Database { handle };
            if code == SQLITE_OK { Ok(database) } else { Err(database.last_error()) }
        }

        fn last_error(&self) -> String {
            // SAFETY: handle came from sqlite3_open; errmsg returns a string
            // that is valid until the next call.
            unsafe { CStr::from_ptr(sqlite3_errmsg(self.handle)) }.to_string_lossy().into_owned()
        }
    }

    impl Drop for Database {
        fn drop(&mut self) {
            println!("(closing)");
            // SAFETY: the handle is open, and never used after this.
            unsafe { sqlite3_close(self.handle) };
        }
    }

    pub fn main() {
        // SAFETY: sqlite3_libversion returns a static C string.
        println!("SQLite {}", unsafe { CStr::from_ptr(sqlite3_libversion()) }.to_string_lossy());

        // ":memory:" is a database that lives only in memory.
        match Database::open(":memory:") {
            Ok(database) => println!("opened, handle at {:p}", database.handle),
            Err(error) => println!("error: {error}"),
        }

        // A file in a folder that does not exist cannot be created.
        match Database::open("/no/such/folder/data.db") {
            Ok(_) => println!("opened?"),
            Err(error) => println!("error: {error}"),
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

// TRY IT: open a file in std::env::temp_dir(), then run `sqlite3 PATH .tables`
// in a terminal while the program sleeps.
