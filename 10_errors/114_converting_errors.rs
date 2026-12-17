// 114: Converting between Option, Result and error types
//
// `ok_or` turns an `Option` into a `Result`. `map_err` changes the error, for
// example to add context. `.ok()` drops the error and leaves an `Option`.
//
// Run: ./run 114

fn read_port(line: &str) -> Result<u16, String> {
    let (_, value) = line.split_once('=').ok_or("missing =")?;
    let port = value
        .parse::<u16>()
        .map_err(|error| format!("bad port {value:?}: {error}"))?;
    Ok(port)
}

fn main() {
    println!("{:?}", read_port("port=8080"));
    println!("{:?}", read_port("port"));
    println!("{:?}", read_port("port=99999"));
    println!("{:?}", "x".parse::<i32>().ok());
}

// TRY IT: reject port 0 with an error message of its own.
