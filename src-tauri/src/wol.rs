use std::net::UdpSocket;

pub const DEFAULT_WOL_BROADCAST: &str = "255.255.255.255";
pub const WOL_PORT: u16 = 9;

pub fn parse_mac_address(input: &str) -> Result<[u8; 6], String> {
    let cleaned: String = input
        .chars()
        .filter(|c| c.is_ascii_hexdigit())
        .collect();

    if cleaned.len() != 12 {
        return Err("MAC address must contain exactly 12 hexadecimal digits (e.g. AA:BB:CC:DD:EE:FF)".to_string());
    }

    let mut mac = [0u8; 6];
    for (i, slot) in mac.iter_mut().enumerate() {
        let pair = &cleaned[i * 2..i * 2 + 2];
        *slot = u8::from_str_radix(pair, 16)
            .map_err(|_| format!("Invalid hexadecimal byte in MAC address: {pair}"))?;
    }
    Ok(mac)
}

pub fn build_magic_packet(mac: [u8; 6]) -> [u8; 102] {
    let mut packet = [0u8; 102];
    packet[0..6].fill(0xFF);
    for i in 0..16 {
        let start = 6 + i * 6;
        packet[start..start + 6].copy_from_slice(&mac);
    }
    packet
}

pub fn send_magic_packet(mac_address: &str, broadcast_addr: Option<&str>) -> Result<(), String> {
    let mac = parse_mac_address(mac_address)?;
    let packet = build_magic_packet(mac);

    let target_ip = broadcast_addr
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(DEFAULT_WOL_BROADCAST);

    let target = if target_ip.contains(':') {
        target_ip.to_string()
    } else {
        format!("{target_ip}:{WOL_PORT}")
    };

    let socket = UdpSocket::bind("0.0.0.0:0")
        .map_err(|e| format!("Failed to bind UDP socket for Wake-on-LAN: {e}"))?;
    socket
        .set_broadcast(true)
        .map_err(|e| format!("Failed to enable UDP broadcast: {e}"))?;
    socket
        .send_to(&packet, &target)
        .map_err(|e| format!("Failed to send Wake-on-LAN packet to {target}: {e}"))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_colon_and_hyphen_mac_formats() {
        assert_eq!(
            parse_mac_address("AA:BB:CC:DD:EE:FF").unwrap(),
            [0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF]
        );
        assert_eq!(
            parse_mac_address("01-23-45-67-89-ab").unwrap(),
            [0x01, 0x23, 0x45, 0x67, 0x89, 0xAB]
        );
        assert!(parse_mac_address("not-a-mac").is_err());
    }

    #[test]
    fn builds_valid_102_byte_magic_packet() {
        let mac = [0x11, 0x22, 0x33, 0x44, 0x55, 0x66];
        let packet = build_magic_packet(mac);
        assert_eq!(&packet[0..6], &[0xFF; 6]);
        for i in 0..16 {
            assert_eq!(&packet[6 + i * 6..12 + i * 6], &mac);
        }
    }
}
