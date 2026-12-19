use rustix::io::{Errno, read};
use std::{
    io::{self, Write},
    net::{IpAddr, Ipv4Addr, SocketAddr},
};

use rustix::net::{AddressFamily, SocketFlags, SocketType, accept, bind, listen, socket_with};

const PORT: u16 = 8080;
const BACKLOG: i32 = 128;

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
    let bind_port = PORT;
    let bind_addr = SocketAddr::new(IpAddr::V4(bind_ip), bind_port);

    if let Err(err) = bind(&sockfd, &bind_addr) {
        eprintln!("bind error: {err}");
        return;
    }
    if let Err(err) = listen(&sockfd, BACKLOG) {
        eprintln!("listen error: {err}");
        return;
    }

    println!("listening on {}", bind_addr);

    loop {
        let client_socket = match accept(&sockfd) {
            Ok(fd) => fd,
            Err(Errno::INTR) => continue,
            Err(err) => {
                eprintln!("accepting connection error: {err}");
                continue;
            }
        };
        println!("someone's connected...");

        if let Err(err) = handle_client(&client_socket) {
            eprintln!("client error: {err}");
        }
        drop(client_socket);
    }
}

fn handle_client(client_socket: &rustix::fd::OwnedFd) -> io::Result<()> {
    const BUFF_SIZE: usize = 4096;
    let mut buf = [0u8; BUFF_SIZE];
    let mut stdout = io::stdout().lock();

    loop {
        let n = match read(client_socket, &mut buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(Errno::INTR) => continue,
            Err(err) => return Err(err.into()),
        };

        match stdout.write_all(&buf[..n]) {
            Ok(()) => {}
            Err(err) if err.kind() == io::ErrorKind::BrokenPipe => break,
            Err(err) => return Err(err),
        }
    }

    Ok(())
}
