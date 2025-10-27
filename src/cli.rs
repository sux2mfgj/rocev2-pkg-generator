use clap::{Parser, Subcommand};
use std::net::Ipv4Addr;

#[derive(Parser)]
#[command(name = "rocev2-pkt-generator")]
#[command(author = "ROCEv2 Packet Generator")]
#[command(version = "0.1.0")]
#[command(about = "Generate and send ROCEv2 (RDMA over Converged Ethernet) packets for testing", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// List available network interfaces
    ListInterfaces,

    /// Send RDMA WRITE packet
    RdmaWrite {
        /// Source MAC address (e.g., 00:11:22:33:44:55)
        #[arg(long)]
        src_mac: String,

        /// Destination MAC address (e.g., 66:77:88:99:aa:bb)
        #[arg(long)]
        dst_mac: String,

        /// Source IP address
        #[arg(long)]
        src_ip: Ipv4Addr,

        /// Destination IP address
        #[arg(long)]
        dst_ip: Ipv4Addr,

        /// Network interface to use
        #[arg(long)]
        interface: String,

        /// Destination Queue Pair number (24-bit)
        #[arg(long, default_value = "1")]
        dest_qp: u32,

        /// Packet Sequence Number (24-bit)
        #[arg(long, default_value = "256")]
        psn: u32,

        /// Remote virtual address (64-bit hex, e.g., 0x1000)
        #[arg(long, default_value = "4096")]
        virtual_address: u64,

        /// Remote key (32-bit hex, e.g., 0x12345678)
        #[arg(long, default_value = "305419896")]
        remote_key: u32,

        /// Payload data (hex string, e.g., "41424344" for "ABCD")
        #[arg(long, default_value = "41424344")]
        payload: String,

        /// Number of packets to send
        #[arg(long, short = 'c', default_value = "1")]
        count: usize,

        /// Interval between packets in milliseconds
        #[arg(long, short = 'i', default_value = "0")]
        interval_ms: u64,
    },

    /// Send RDMA READ request packet
    RdmaRead {
        /// Source MAC address
        #[arg(long)]
        src_mac: String,

        /// Destination MAC address
        #[arg(long)]
        dst_mac: String,

        /// Source IP address
        #[arg(long)]
        src_ip: Ipv4Addr,

        /// Destination IP address
        #[arg(long)]
        dst_ip: Ipv4Addr,

        /// Network interface to use
        #[arg(long)]
        interface: String,

        /// Destination Queue Pair number (24-bit)
        #[arg(long, default_value = "1")]
        dest_qp: u32,

        /// Packet Sequence Number (24-bit)
        #[arg(long, default_value = "256")]
        psn: u32,

        /// Remote virtual address (64-bit)
        #[arg(long, default_value = "4096")]
        virtual_address: u64,

        /// Remote key (32-bit)
        #[arg(long, default_value = "305419896")]
        remote_key: u32,

        /// DMA length (bytes to read)
        #[arg(long, default_value = "1024")]
        dma_length: u32,

        /// Number of packets to send
        #[arg(long, short = 'c', default_value = "1")]
        count: usize,

        /// Interval between packets in milliseconds
        #[arg(long, short = 'i', default_value = "0")]
        interval_ms: u64,
    },

    /// Send UD (Unreliable Datagram) SEND packet
    UdSend {
        /// Source MAC address
        #[arg(long)]
        src_mac: String,

        /// Destination MAC address
        #[arg(long)]
        dst_mac: String,

        /// Source IP address
        #[arg(long)]
        src_ip: Ipv4Addr,

        /// Destination IP address
        #[arg(long)]
        dst_ip: Ipv4Addr,

        /// Network interface to use
        #[arg(long)]
        interface: String,

        /// Destination Queue Pair number (24-bit)
        #[arg(long, default_value = "1")]
        dest_qp: u32,

        /// Source Queue Pair number (24-bit)
        #[arg(long, default_value = "1")]
        src_qp: u32,

        /// Packet Sequence Number (24-bit)
        #[arg(long, default_value = "256")]
        psn: u32,

        /// Queue Key (32-bit)
        #[arg(long, default_value = "2147549184")]
        q_key: u32,

        /// Payload data (hex string, e.g., "41424344" for "ABCD")
        #[arg(long, default_value = "41424344")]
        payload: String,

        /// Number of packets to send
        #[arg(long, short = 'c', default_value = "1")]
        count: usize,

        /// Interval between packets in milliseconds
        #[arg(long, short = 'i', default_value = "0")]
        interval_ms: u64,
    },
}

/// MACアドレス文字列をパース
pub fn parse_mac_address(mac_str: &str) -> anyhow::Result<pnet::util::MacAddr> {
    let parts: Vec<&str> = mac_str.split(':').collect();
    if parts.len() != 6 {
        anyhow::bail!("Invalid MAC address format: {}", mac_str);
    }

    let mut octets = [0u8; 6];
    for (i, part) in parts.iter().enumerate() {
        octets[i] = u8::from_str_radix(part, 16)
            .map_err(|_| anyhow::anyhow!("Invalid MAC address octet: {}", part))?;
    }

    Ok(pnet::util::MacAddr::new(
        octets[0], octets[1], octets[2], octets[3], octets[4], octets[5],
    ))
}

/// 16進数文字列をバイト列にパース
pub fn parse_hex_payload(hex_str: &str) -> anyhow::Result<Vec<u8>> {
    if hex_str.len() % 2 != 0 {
        anyhow::bail!("Hex string must have even length");
    }

    (0..hex_str.len())
        .step_by(2)
        .map(|i| {
            u8::from_str_radix(&hex_str[i..i + 2], 16)
                .map_err(|_| anyhow::anyhow!("Invalid hex byte: {}", &hex_str[i..i + 2]))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_mac_address() {
        let mac = parse_mac_address("00:11:22:33:44:55").unwrap();
        assert_eq!(format!("{}", mac), "00:11:22:33:44:55");
    }

    #[test]
    fn test_parse_hex_payload() {
        let payload = parse_hex_payload("41424344").unwrap();
        assert_eq!(payload, vec![0x41, 0x42, 0x43, 0x44]);
    }

    #[test]
    fn test_parse_hex_payload_invalid() {
        let result = parse_hex_payload("41424"); // odd length (5 chars)
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_mac_address_invalid() {
        let result = parse_mac_address("invalid");
        assert!(result.is_err());
    }
}
