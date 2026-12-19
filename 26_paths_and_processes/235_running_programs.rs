// 235: Running other programs
//
// std::process::Command starts another program. You add its arguments one by
// one, so there is no shell, and no need to quote anything. Then:
//
// - output() waits for it and collects everything it printed
// - status() waits for it, letting it print to your terminal
// - spawn() starts it and returns at once (lesson 236)
//
// Run: ./run 235

use std::process::Command;

fn main() {
    let output = Command::new("echo").args(["hello", "from", "echo"]).output().unwrap();
    println!("status: {}", output.status);
    println!("stdout: {:?}", String::from_utf8_lossy(&output.stdout));

    // No shell: * and $HOME are passed on as they are.
    let output = Command::new("echo").arg("*.rs $HOME").output().unwrap();
    print!("{}", String::from_utf8_lossy(&output.stdout));

    // A program that fails: ls of a missing file.
    let output = Command::new("ls").arg("no-such-file").output().unwrap();
    println!("success: {}, code: {:?}", output.status.success(), output.status.code());
    print!("stderr: {}", String::from_utf8_lossy(&output.stderr));

    // A program that does not exist is an error when starting it.
    match Command::new("no-such-program").output() {
        Ok(_) => println!("it ran?"),
        Err(error) => println!("{:?}: {error}", error.kind()),
    }

    // Setting its environment and folder, for that program only.
    let output = Command::new("sh")
        .args(["-c", "echo $GREETING from $(pwd)"])
        .env("GREETING", "hi")
        .current_dir("/")
        .output()
        .unwrap();
    print!("{}", String::from_utf8_lossy(&output.stdout));

    // status(): the child shares this terminal, so its output appears
    // directly, in order with ours.
    println!("--- git log, from status()");
    let status = Command::new("git").args(["log", "--oneline", "-3"]).status();
    println!("--- {status:?}");
}

// TRY IT: run `cargo --version` and print just the version number.
