// 211: Exit codes
//
// Other programs judge success by the exit code: 0 is success, anything else
// is failure. Returning an `ExitCode` from `main` lets every value be dropped
// properly first, whereas `std::process::exit` stops immediately.
//
// This program exits with code 2 on purpose.
//
// Run: ./run 211

use std::process::ExitCode;

fn check(config: &str) -> Result<(), String> {
    if config.contains("port=") {
        Ok(())
    } else {
        Err(format!("no port in {config:?}"))
    }
}

fn main() -> ExitCode {
    if check("port=80").is_ok() {
        println!("first config is fine");
    }

    match check("host=localhost") {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(2)
        }
    }
}

// TRY IT: run `./run 211; echo $?`, then make the second config valid and run
// it again.
