pub const RCODE_SERVFAIL: u8 = 2;
pub const RCODE_REFUSED: u8 = 5;

pub fn parse_qname(packet: &[u8]) -> Result<(String, usize), &'static str> {
    if packet.len() < 12 {
        return Err("Pachet DNS prea scurt");
    }

    let qdcount = u16::from_be_bytes([packet[4], packet[5]]);
    if qdcount != 1 {
        return Err("Sunt suportate doar interogarile cu o singura intrebare (QDCOUNT == 1)");
    }

    let mut pos = 12;
    let mut labels = Vec::new();

    loop {
        if pos >= packet.len() {
            return Err("Sfarsit neasteptat al pachetului in QNAME");
        }

        let len = packet[pos] as usize;
        if len == 0 {
            pos += 1;
            break;
        }

        if (len & 0xC0) != 0 {
            return Err("Compresie nevalida sau nesuportata in QNAME");
        }

        pos += 1;
        if pos + len > packet.len() {
            return Err("Lungimea etichetei depaseste dimensiunea pachetului");
        }

        let label = std::str::from_utf8(&packet[pos..pos + len])
            .map_err(|_| "Eticheta UTF-8 invalida")?;
        labels.push(label.to_ascii_lowercase());
        pos += len;
    }

    if pos + 4 > packet.len() {
        return Err("Lipsesc QTYPE/QCLASS");
    }

    Ok((labels.join("."), pos + 4))
}

pub fn build_error_response(request: &[u8], question_end_offset: usize, rcode: u8) -> Vec<u8> {
    let mut response = request[..question_end_offset].to_vec();

    // QR=1, pastram OPCODE si RD, resetam AA si TC
    response[2] = (request[2] & 0x79) | 0x80;

    // RA=1, Z=0, setam RCODE
    response[3] = 0x80 | (rcode & 0x0F);

    // ANCOUNT, NSCOUNT, ARCOUNT = 0
    response[6..12].fill(0);

    response
}