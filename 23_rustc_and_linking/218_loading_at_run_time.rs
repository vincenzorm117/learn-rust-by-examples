// 218: Loading a library while running
//
// A program can also open a shared library on its own, at any moment, by
// path: dlopen opens it, dlsym looks up a function by name, and dlclose closes
// it. This is how plugins work: the program is built without knowing which
// libraries it will load.
//
// dlsym only finds a name, so it cannot know the function's type. Getting
// that right is up to you, which is why calling the result is unsafe.
// (Section 21 covers unsafe code and extern "C".) Crates such as libloading
// wrap all this in a safer interface.
//
// Run: ./run 218

#[cfg(unix)]
mod plugins {
    use std::ffi::{CStr, CString, c_char, c_int, c_void};
    use std::fs;
    use std::path::Path;
    use std::process::Command;

    unsafe extern "C" {
        fn dlopen(path: *const c_char, flags: c_int) -> *mut c_void;
        fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
        fn dlclose(handle: *mut c_void) -> c_int;
        fn dlerror() -> *const c_char;
    }
    const RTLD_NOW: c_int = 2; // resolve every name at once

    fn build_plugin(dir: &Path, name: &str, body: &str) -> String {
        let source = format!(
            "#[unsafe(no_mangle)]
pub extern \"C\" fn transform(x: i32) -> i32 {{
    {body}
}}
"
        );
        let extension = if cfg!(target_os = "macos") { "dylib" } else { "so" };
        let file = format!("lib{name}.{extension}");
        fs::write(dir.join(format!("{name}.rs")), source).unwrap();
        println!("$ rustc --crate-type=cdylib {name}.rs");
        let status = Command::new("rustc")
            .args(["--edition", "2024", "--crate-type=cdylib", &format!("{name}.rs")])
            .current_dir(dir)
            .status()
            .unwrap();
        assert!(status.success());
        dir.join(file).to_str().unwrap().to_string()
    }

    fn last_error() -> String {
        // SAFETY: dlerror returns null or a valid C string.
        let error = unsafe { dlerror() };
        if error.is_null() {
            return "unknown error".to_string();
        }
        // SAFETY: checked for null above.
        unsafe { CStr::from_ptr(error) }.to_string_lossy().into_owned()
    }

    fn load_and_call(path: &str, value: i32) {
        let c_path = CString::new(path).unwrap();
        // SAFETY: c_path is a valid C string.
        let handle = unsafe { dlopen(c_path.as_ptr(), RTLD_NOW) };
        if handle.is_null() {
            println!("dlopen failed: {}", last_error());
            return;
        }
        // SAFETY: handle is open, and the name is a valid C string.
        let symbol = unsafe { dlsym(handle, c"transform".as_ptr()) };
        if symbol.is_null() {
            println!("no transform: {}", last_error());
        } else {
            // SAFETY: the plugins define transform as extern "C" fn(i32) -> i32.
            let transform: extern "C" fn(i32) -> i32 = unsafe { std::mem::transmute(symbol) };
            println!("{} turns {value} into {}", Path::new(path).file_name().unwrap().display(), transform(value));
        }
        // SAFETY: handle is open, and `transform` is not used after this.
        unsafe { dlclose(handle) };
    }

    pub fn main() {
        let dir = std::env::temp_dir().join(format!("lesson-218-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();

        let plugins = [
            build_plugin(&dir, "double", "x * 2"),
            build_plugin(&dir, "square", "x * x"),
            build_plugin(&dir, "negate", "-x"),
        ];
        for plugin in &plugins {
            load_and_call(plugin, 7);
        }
        load_and_call("/no/such/plugin.dylib", 7);

        fs::remove_dir_all(&dir).unwrap();
    }
}

#[cfg(unix)]
fn main() {
    plugins::main();
}

#[cfg(not(unix))]
fn main() {
    println!("This lesson needs macOS or Linux.");
}

// TRY IT: give each plugin a second function, `name`, that returns a
// *const c_char, and print it next to the result.
