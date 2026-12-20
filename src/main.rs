use libc::sigaction;
use rustix::{
    io::{Errno, read},
    net::sockopt,
};
use std::{
    io::{self, Write},
    net::{Ipv4Addr, SocketAddrV4},
};

use rustix::net::{AddressFamily, SocketFlags, SocketType, accept, bind, listen, socket_with};

const PORT: u16 = 8080;
const BACKLOG: i32 = 128;

fn ignore_sigpipe() -> io::Result<()> {
    unsafe {
        let mut sa: sigaction = std::mem::zeroed();
        sa.sa_sigaction = libc::SIG_IGN;
        libc::sigemptyset(&mut sa.sa_mask);
        sa.sa_flags = 0;

        if libc::sigaction(libc::SIGPIPE, &sa, std::ptr::null_mut()) != 0 {
            return Err(io::Error::last_os_error());
        }
    }

    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    ignore_sigpipe()?;

    let sockfd = socket_with(
        AddressFamily::INET,
        SocketType::STREAM,
        SocketFlags::CLOEXEC,
        None,
    )?;

    sockopt::set_socket_reuseaddr(&sockfd, true)?;

    let bind_addr = SocketAddrV4::new(Ipv4Addr::LOCALHOST, PORT);
    bind(&sockfd, &bind_addr)?;
    listen(&sockfd, BACKLOG)?;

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
