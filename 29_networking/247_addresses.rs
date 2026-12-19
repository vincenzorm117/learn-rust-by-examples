// 247: Addresses
//
// A network address is an IP address plus a port: 127.0.0.1:8080. std::net
// has types for both versions of IP and for the pair, SocketAddr. They parse
// from text with parse(), like numbers (lesson 071).
//
// Functions that connect take `impl ToSocketAddrs`, so they also accept text
// such as "localhost:8080", which they look up (DNS) to get addresses. All
// lessons in this section use only 127.0.0.1, the loopback address: this
// computer talking to itself, with no network needed.
//
// Run: ./run 247

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, ToSocketAddrs};

fn main() {
    let addr: SocketAddr = "127.0.0.1:8080".parse().unwrap();
    println!("{addr} ip={} port={} v4={}", addr.ip(), addr.port(), addr.is_ipv4());

    let v6: SocketAddr = "[::1]:443".parse().unwrap(); // IPv6 goes in brackets
    println!("{v6} {}", v6.ip().is_loopback());

    println!("{:?}", "127.0.0.1".parse::<SocketAddr>().map_err(|error| error.to_string()));
    println!("{:?}", "300.1.1.1:80".parse::<SocketAddr>().is_err());

    // Building one from parts.
    let local = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 3000);
    println!("{local} {}", Ipv6Addr::LOCALHOST);

    // Questions about an address.
    for text in ["127.0.0.1", "192.168.1.20", "10.0.0.1", "8.8.8.8", "0.0.0.0"] {
        let ip: Ipv4Addr = text.parse().unwrap();
        println!(
            "{ip:<13} loopback={:<5} private={:<5} unspecified={}",
            ip.is_loopback(),
            ip.is_private(),
            ip.is_unspecified()
        );
    }

    // Looking up a name. "localhost" is answered by the computer itself.
    let found: Vec<SocketAddr> = "localhost:8080".to_socket_addrs().unwrap().collect();
    println!("localhost is {found:?}");

    // Port 0 means "pick any free port" when you listen (lesson 248).
    println!("{}", SocketAddr::from(([127, 0, 0, 1], 0)));
}

// TRY IT: look up "example.com:80" (this needs a network connection), and
// print the addresses you get.
