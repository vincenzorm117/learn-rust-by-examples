// Worked answers for quiz 23: rustc and linking
//
// There is often more than one good answer. If the tests pass, yours is fine.

// 1. Arguments for rustc that compile app.rs with the 2024 edition, with
// optimisation, into a program named app_fast. (Lesson 213)
fn optimised_build_args() -> Vec<&'static str> {
    vec!["--edition", "2024", "-O", "-o", "app_fast", "app.rs"]
}

// 2. Arguments that compile shapes.rs into a Rust library, libshapes.rlib.
// (Lesson 215)
fn rlib_args() -> Vec<&'static str> {
    vec!["--edition", "2024", "--crate-type=rlib", "shapes.rs"]
}

// 3. Arguments that compile main.rs, which calls shapes::area, into a program
// named main, using the library from challenge 2. The test deletes the
// library before it runs main. (Lesson 215)
fn link_rlib_args() -> Vec<&'static str> {
    vec!["--edition", "2024", "main.rs", "--extern", "shapes=libshapes.rlib"]
}

// 4. The file name that rustc gives a library, for a crate type ("rlib",
// "staticlib" or "cdylib") and an operating system ("macos", "linux" or
// "windows"). On Windows, a staticlib is NAME.lib, a cdylib is NAME.dll, and
// an rlib is the same everywhere. (Lessons 215-217)
fn library_file_name(crate_name: &str, kind: &str, os: &str) -> String {
    let extension = match (kind, os) {
        ("rlib", _) => return format!("lib{crate_name}.rlib"),
        ("staticlib", "windows") => return format!("{crate_name}.lib"),
        ("cdylib", "windows") => return format!("{crate_name}.dll"),
        ("staticlib", _) => "a",
        ("cdylib", "macos") => "dylib",
        ("cdylib", _) => "so",
        _ => panic!("unknown crate type: {kind}"),
    };
    format!("lib{crate_name}.{extension}")
}

// 5. The source code of a library with a function `triple` that C can call
// as `int triple(int)`. The test builds it as a staticlib and links it into a
// C program. (Lesson 216)
fn triple_source() -> &'static str {
    "#[unsafe(no_mangle)]
pub extern \"C\" fn triple(x: i32) -> i32 {
    x * 3
}
"
}

// 6. Arguments that compile main.rs, which uses #[link(name = "mathlib")],
// against libmathlib in the current folder, so that main finds the library
// next to itself when it runs, wherever it is run from. Use cfg! for the
// difference between macOS and Linux. (Lesson 217)
fn rpath_link_args() -> Vec<String> {
    // @executable_path (macOS) and $ORIGIN (Linux) both mean the folder
    // that holds the program.
    let rpath = if cfg!(target_os = "macos") { "@executable_path" } else { "$ORIGIN" };
    vec![
        "--edition".to_string(),
        "2024".to_string(),
        "main.rs".to_string(),
        "-L".to_string(),
        ".".to_string(),
        "-C".to_string(),
        format!("link-arg=-Wl,-rpath,{rpath}"),
    ]
}

// 7. Read the output of `otool -L program`, and answer with the paths of the
// libraries in it. The first line names the program itself, and each further
// line is a tab, a path, and a version in brackets. (Lesson 217)
fn linked_libraries(otool_output: &str) -> Vec<String> {
    otool_output
        .lines()
        .skip(1)
        .filter_map(|line| line.trim().split(" (").next())
        .filter(|path| !path.is_empty())
        .map(String::from)
        .collect()
}

// 8. A safe plugin type around dlopen. `open` answers Err with dlerror's
// message if the file cannot be opened. `call` looks up a function of type
// extern "C" fn(i32) -> i32 and calls it, or answers None if there is no such
// name. Dropping the plugin closes it. (Lesson 218)
#[cfg(unix)]
use std::ffi::{CStr, CString, c_char, c_int, c_void};

#[cfg(unix)]
unsafe extern "C" {
    fn dlopen(path: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
    fn dlclose(handle: *mut c_void) -> c_int;
    fn dlerror() -> *const c_char;
}
#[cfg(unix)]
const RTLD_NOW: c_int = 2;

#[cfg(unix)]
struct Plugin {
    handle: *mut c_void,
}

#[cfg(unix)]
impl Plugin {
    fn open(path: &str) -> Result<Plugin, String> {
        let c_path = CString::new(path).map_err(|_| "the path contains a zero byte".to_string())?;
        // SAFETY: c_path is a valid C string.
        let handle = unsafe { dlopen(c_path.as_ptr(), RTLD_NOW) };
        if handle.is_null() {
            // SAFETY: after a failed dlopen, dlerror returns a valid C string.
            let message = unsafe { CStr::from_ptr(dlerror()) };
            return Err(message.to_string_lossy().into_owned());
        }
        Ok(Plugin { handle })
    }

    fn call(&self, name: &str, x: i32) -> Option<i32> {
        let name = CString::new(name).ok()?;
        // SAFETY: the handle stays open while self exists.
        let symbol = unsafe { dlsym(self.handle, name.as_ptr()) };
        if symbol.is_null() {
            return None;
        }
        // SAFETY: the challenge promises that every function has this type.
        let function: extern "C" fn(i32) -> i32 = unsafe { std::mem::transmute(symbol) };
        Some(function(x))
    }
}

#[cfg(unix)]
impl Drop for Plugin {
    fn drop(&mut self) {
        // SAFETY: the handle is open, and no function from it outlives self,
        // because call does not hand them out.
        unsafe { dlclose(self.handle) };
    }
}
