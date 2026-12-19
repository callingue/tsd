use rustix::io::{Errno, read};
use std::{
    io::{self, Write},
    net::{IpAddr, Ipv4Addr, SocketAddr},
};

use rustix::net::{AddressFamily, SocketFlags, SocketType, accept, bind, listen, socket_with};

fn main() {
    let sockfd = match socket_with(
        AddressFamily::INET,
        SocketType::STREAM,
        SocketFlags::CLOEXEC,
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

    if let Err(err) = bind(&sockfd, &bind_addr) {
        eprintln!("bind error: {err}");
        return;
    }
    if let Err(err) = listen(&sockfd, 128) {
        eprintln!("listen error: {err}");
        return;
    }

    println!("listening on {}", bind_addr);

    loop {
        const BUFF_SIZE: usize = 4096;
        let mut buf = [0u8; BUFF_SIZE];
        let client_socket = match accept(&sockfd) {
            Ok(fd) => fd,
            Err(Errno::INTR) => continue,
            Err(err) => {
                eprintln!("accepting connection error: {err}");
                continue;
            }
        };
        println!("someone's connected...");

        loop {
            let n = match read(&client_socket, &mut buf) {
                Ok(0) => break,
                Ok(n) => n,
                Err(Errno::INTR) => continue,
                Err(err) => {
                    eprintln!("read error: {err}");
                    break;
                }
            };

            if let Err(err) = io::stdout().write_all(&buf[..n]) {
                eprintln!("error while trying to write bytes from buffer to stdout: {err}");
                return;
            }
            if let Err(err) = io::stdout().flush() {
                eprintln!("error while trying to flush stdout: {err}");
                return;
            }
        }
    }
}
