// 236: Talking to a running program
//
// spawn() starts a program and returns a Child at once. With Stdio::piped(),
// its stdin and stdout become pipes that you write to and read from, so your
// program can feed it data and use its answer. wait() and wait_with_output()
// then wait for it to finish.
//
// Run: ./run 236

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

fn main() {
    // Give `sort` some lines, and read them back sorted.
    let mut child = Command::new("sort").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();

    {
        let mut stdin = child.stdin.take().unwrap();
        stdin.write_all(b"pear\napple\nfig\n").unwrap();
    } // dropping stdin closes the pipe: sort sees the end of its input

    let output = child.wait_with_output().unwrap();
    print!("{}", String::from_utf8_lossy(&output.stdout));

    // Read a program's output line by line, while it is still running.
    let mut child = Command::new("sh")
        .args(["-c", "for i in 1 2 3; do echo line $i; sleep 0.1; done"])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let stdout = child.stdout.take().unwrap();
    for line in BufReader::new(stdout).lines() {
        println!("got {:?}", line.unwrap());
    }
    println!("{}", child.wait().unwrap());

    // A pipeline, like `printf ... | tr a-z A-Z` in a shell: the first
    // program's stdout becomes the second one's stdin.
    let mut first = Command::new("printf").arg("shout this\n").stdout(Stdio::piped()).spawn().unwrap();
    let second = Command::new("tr").args(["a-z", "A-Z"]).stdin(first.stdout.take().unwrap()).output().unwrap();
    print!("{}", String::from_utf8_lossy(&second.stdout));
    first.wait().unwrap(); // collect its exit status, so it does not linger

    // Stopping a program that would run forever.
    let mut endless = Command::new("sleep").arg("100").spawn().unwrap();
    println!("{:?}", endless.try_wait().unwrap()); // None: still running
    endless.kill().unwrap();
    println!("{}", endless.wait().unwrap());
}

// TRY IT: run `wc -w`, write a sentence to it, and parse the number it
// prints.
