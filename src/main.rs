use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use rustix::net::{AddressFamily, SocketFlags, SocketType, bind, listen, socket_with};

fn main() {
    let sockfd = match socket_with(
        AddressFamily::UNIX,
        SocketType::STREAM,
        SocketFlags::CLOEXEC | SocketFlags::NONBLOCK,
        None,
    ) {
        Ok(fd) => fd,
        Err(err) => {
            eprintln!("socket error: {err}");
            return;
        }
    };

    let bind_ip = Ipv4Addr::LOCALHOST;
    let bind_port = 8080;
    let bind_addr = SocketAddr::new(IpAddr::V4(bind_ip), bind_port);

    bind(&sockfd, &bind_addr);
    listen(&sockfd, 128);
    println!("listening on {}", bind_addr);
}
