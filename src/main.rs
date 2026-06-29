use dns_lookup::getnameinfo;
use std::net::{IpAddr, SocketAddr};

fn main() {
    let ip: IpAddr = "127.0.0.1".parse().unwrap();
    let port = 22;
    let socket: SocketAddr = (ip, port).into();

    let (name, service) = match getnameinfo(&socket, 0) {
        Ok((n, s)) => (n, s),
        Err(e) => panic!("Failed to lookup socket {:?}", e),
    };

    println!("Hostname: {:?}", name);
    println!("Service: {:?}", service);
}
