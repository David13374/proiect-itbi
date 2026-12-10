mod blocklist;
mod config;
mod dns_packet;
mod handler;

#[cfg(test)]
mod blocklist_tests;

use std::net::UdpSocket;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use blocklist::Blocklist;
use config::Config;
use handler::handle_client_query;

fn main() -> std::io::Result<()> {
    let config = Config::from_args();
    let blocklist = Arc::new(Blocklist::load_from_file(&config.blocklist_path)?);

    let bind_addr = format!("127.0.0.1:{}", config.listen_port);
    let socket = Arc::new(UdpSocket::bind(&bind_addr)?);
    let upstream_addr = Arc::new(config.upstream_dns);
    let timeout = Duration::from_millis(config.timeout_ms);

    println!("DNSBlock asculta pe {}", bind_addr);
    println!("Resolver upstream: {}", upstream_addr);
    println!("Domenii incarcate in blocklist: {}", blocklist.len());

    let mut buf = [0u8; 4096];
    loop {
        match socket.recv_from(&mut buf) {
            Ok((len, client_addr)) => {
                let packet = buf[..len].to_vec();
                let socket_clone = Arc::clone(&socket);
                let blocklist_clone = Arc::clone(&blocklist);
                let upstream_clone = Arc::clone(&upstream_addr);

                thread::spawn(move || {
                    handle_client_query(
                        &socket_clone,
                        client_addr,
                        &packet,
                        &blocklist_clone,
                        &upstream_clone,
                        timeout,
                    );
                });
            }
            Err(e) => {
                eprintln!("Eroare la receptia pachetului UDP: {}", e);
            }
        }
    }
}