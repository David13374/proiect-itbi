use std::net::{SocketAddr, UdpSocket};
use std::time::Duration;

use crate::blocklist::Blocklist;
use crate::dns_packet::{build_error_response, parse_qname, RCODE_REFUSED, RCODE_SERVFAIL};

pub fn handle_client_query(
    server_socket: &UdpSocket,
    client_addr: SocketAddr,
    packet: &[u8],
    blocklist: &Blocklist,
    upstream_addr: &str,
    timeout: Duration,
) {
    let (domain, question_end) = match parse_qname(packet) {
        Ok(res) => res,
        Err(e) => {
            eprintln!("[{}] Cerere ignorata: {}", client_addr, e);
            return;
        }
    };

    // 1. Verificare blocklist -> REFUSED
    if blocklist.is_blocked(&domain) {
        println!("[{}] BLOCAT: {} -> REFUSED", client_addr, domain);
        let response = build_error_response(packet, question_end, RCODE_REFUSED);
        let _ = server_socket.send_to(&response, client_addr);
        return;
    }

    // 2. Creare socket efemer pentru comunicarea cu resolver-ul upstream
    let upstream_socket = match UdpSocket::bind("0.0.0.0:0") {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Eroare la crearea socket-ului upstream: {}", e);
            return;
        }
    };

    if let Err(e) = upstream_socket.set_read_timeout(Some(timeout)) {
        eprintln!("Eroare la setarea timeout-ului: {}", e);
        return;
    }

    if let Err(e) = upstream_socket.send_to(packet, upstream_addr) {
        eprintln!("Eroare la trimiterea catre upstream: {}", e);
        let servfail = build_error_response(packet, question_end, RCODE_SERVFAIL);
        let _ = server_socket.send_to(&servfail, client_addr);
        return;
    }

    // 3. Receptie raspuns sau timeout -> SERVFAIL
    let mut buf = [0u8; 4096];
    match upstream_socket.recv_from(&mut buf) {
        Ok((len, _)) => {
            println!("[{}] PERMIS: {} -> Forwarded", client_addr, domain);
            let _ = server_socket.send_to(&buf[..len], client_addr);
        }
        Err(_) => {
            println!("[{}] TIMEOUT: {} -> SERVFAIL", client_addr, domain);
            let servfail = build_error_response(packet, question_end, RCODE_SERVFAIL);
            let _ = server_socket.send_to(&servfail, client_addr);
        }
    }
}