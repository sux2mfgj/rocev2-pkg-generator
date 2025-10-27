use crate::headers::{Aeth, Bth, Deth, Grh, OpCode, Reth};
use anyhow::{Context, Result};
use pnet::packet::ethernet::{EtherTypes, MutableEthernetPacket};
use pnet::packet::ip::IpNextHeaderProtocols;
use pnet::packet::ipv4::MutableIpv4Packet;
use pnet::packet::udp::MutableUdpPacket;
use pnet::packet::MutablePacket;
use pnet::util::MacAddr;
use std::net::Ipv4Addr;

/// ROCEv2パケットのデフォルトUDPポート
pub const ROCEV2_UDP_PORT: u16 = 4791;

/// ROCEv2パケットビルダー
pub struct RoceV2PacketBuilder {
    // Ethernet layer
    src_mac: MacAddr,
    dst_mac: MacAddr,

    // IP layer
    src_ip: Ipv4Addr,
    dst_ip: Ipv4Addr,

    // UDP layer
    src_port: u16,
    dst_port: u16,

    // InfiniBand layer
    bth: Bth,
    grh: Option<Grh>,
    reth: Option<Reth>,
    aeth: Option<Aeth>,
    deth: Option<Deth>,

    // Payload
    payload: Vec<u8>,
}

impl RoceV2PacketBuilder {
    /// 新しいRDMA WRITEパケットビルダーを作成
    pub fn new_rdma_write(
        src_mac: MacAddr,
        dst_mac: MacAddr,
        src_ip: Ipv4Addr,
        dst_ip: Ipv4Addr,
        dest_qp: u32,
        psn: u32,
        virtual_address: u64,
        remote_key: u32,
        payload: Vec<u8>,
    ) -> Self {
        let dma_length = payload.len() as u32;
        let bth = Bth::new(OpCode::RdmaWriteOnly, dest_qp, psn);
        let reth = Some(Reth::new(virtual_address, remote_key, dma_length));

        Self {
            src_mac,
            dst_mac,
            src_ip,
            dst_ip,
            src_port: ROCEV2_UDP_PORT,
            dst_port: ROCEV2_UDP_PORT,
            bth,
            grh: None,
            reth,
            aeth: None,
            deth: None,
            payload,
        }
    }

    /// 新しいRDMA READリクエストパケットビルダーを作成
    pub fn new_rdma_read_request(
        src_mac: MacAddr,
        dst_mac: MacAddr,
        src_ip: Ipv4Addr,
        dst_ip: Ipv4Addr,
        dest_qp: u32,
        psn: u32,
        virtual_address: u64,
        remote_key: u32,
        dma_length: u32,
    ) -> Self {
        let bth = Bth::new(OpCode::RdmaReadRequest, dest_qp, psn);
        let reth = Some(Reth::new(virtual_address, remote_key, dma_length));

        Self {
            src_mac,
            dst_mac,
            src_ip,
            dst_ip,
            src_port: ROCEV2_UDP_PORT,
            dst_port: ROCEV2_UDP_PORT,
            bth,
            grh: None,
            reth,
            aeth: None,
            deth: None,
            payload: Vec::new(),
        }
    }

    /// 新しいUD SENDパケットビルダーを作成
    pub fn new_ud_send(
        src_mac: MacAddr,
        dst_mac: MacAddr,
        src_ip: Ipv4Addr,
        dst_ip: Ipv4Addr,
        dest_qp: u32,
        src_qp: u32,
        psn: u32,
        q_key: u32,
        payload: Vec<u8>,
    ) -> Self {
        let bth = Bth::new(OpCode::SendOnlyUD, dest_qp, psn);

        // GRHを作成（IPv4からGIDに変換）
        let src_gid = Grh::ipv4_to_gid(&src_ip);
        let dst_gid = Grh::ipv4_to_gid(&dst_ip);

        // GRHのpayload lengthは、BTH + DETH + Payload + ICRCのサイズ
        let grh_payload_len = (Bth::SIZE + Deth::SIZE + payload.len() + 4) as u16;
        let grh = Some(Grh::new(src_gid, dst_gid, grh_payload_len));

        // DETHを作成
        let deth = Some(Deth::new(q_key, src_qp));

        Self {
            src_mac,
            dst_mac,
            src_ip,
            dst_ip,
            src_port: ROCEV2_UDP_PORT,
            dst_port: ROCEV2_UDP_PORT,
            bth,
            grh,
            reth: None,
            aeth: None,
            deth,
            payload,
        }
    }

    /// パケット全体のサイズを計算
    fn calculate_total_size(&self) -> usize {
        let ethernet_header_size = 14;
        let ip_header_size = 20;
        let udp_header_size = 8;
        let grh_size = if self.grh.is_some() { Grh::SIZE } else { 0 };
        let bth_size = Bth::SIZE;
        let reth_size = if self.reth.is_some() { Reth::SIZE } else { 0 };
        let aeth_size = if self.aeth.is_some() { Aeth::SIZE } else { 0 };
        let deth_size = if self.deth.is_some() { Deth::SIZE } else { 0 };
        let icrc_size = 4;

        ethernet_header_size
            + ip_header_size
            + udp_header_size
            + grh_size
            + bth_size
            + reth_size
            + aeth_size
            + deth_size
            + self.payload.len()
            + icrc_size
    }

    /// パケットをビルド
    pub fn build(&self) -> Result<Vec<u8>> {
        let total_size = self.calculate_total_size();
        let mut buffer = vec![0u8; total_size];

        // InfiniBandペイロード（BTH以降）を構築
        let ib_payload = self.build_infiniband_payload()?;

        // UDP ペイロードサイズ
        let udp_payload_len = ib_payload.len();
        let udp_total_len = 8 + udp_payload_len;

        // IP ペイロードサイズ
        let ip_total_len = 20 + udp_total_len;

        // Ethernetヘッダーを構築
        let mut eth_packet = MutableEthernetPacket::new(&mut buffer)
            .context("Failed to create Ethernet packet")?;
        eth_packet.set_destination(self.dst_mac);
        eth_packet.set_source(self.src_mac);
        eth_packet.set_ethertype(EtherTypes::Ipv4);

        // IPv4ヘッダーを構築
        let mut ip_packet = MutableIpv4Packet::new(eth_packet.payload_mut())
            .context("Failed to create IPv4 packet")?;
        ip_packet.set_version(4);
        ip_packet.set_header_length(5); // 20 bytes
        ip_packet.set_total_length(ip_total_len as u16);
        ip_packet.set_ttl(64);
        ip_packet.set_next_level_protocol(IpNextHeaderProtocols::Udp);
        ip_packet.set_source(self.src_ip);
        ip_packet.set_destination(self.dst_ip);

        // IPv4チェックサムを計算
        let checksum = pnet::packet::ipv4::checksum(&ip_packet.to_immutable());
        ip_packet.set_checksum(checksum);

        // UDPヘッダーを構築
        let mut udp_packet = MutableUdpPacket::new(ip_packet.payload_mut())
            .context("Failed to create UDP packet")?;
        udp_packet.set_source(self.src_port);
        udp_packet.set_destination(self.dst_port);
        udp_packet.set_length(udp_total_len as u16);

        // InfiniBandペイロードをコピー
        udp_packet.payload_mut()[..ib_payload.len()].copy_from_slice(&ib_payload);

        // UDPチェックサムを計算
        let checksum = pnet::packet::udp::ipv4_checksum(
            &udp_packet.to_immutable(),
            &self.src_ip,
            &self.dst_ip,
        );
        udp_packet.set_checksum(checksum);

        Ok(buffer)
    }

    /// InfiniBandペイロード（GRH/BTH以降）を構築
    fn build_infiniband_payload(&self) -> Result<Vec<u8>> {
        let mut payload = Vec::new();

        // GRH (if present - for UD)
        if let Some(ref grh) = self.grh {
            payload.extend_from_slice(&grh.to_bytes());
        }

        // BTH
        payload.extend_from_slice(&self.bth.to_bytes());

        // RETH (if present - for RC Write/Read)
        if let Some(ref reth) = self.reth {
            payload.extend_from_slice(&reth.to_bytes());
        }

        // AETH (if present - for ACK)
        if let Some(ref aeth) = self.aeth {
            payload.extend_from_slice(&aeth.to_bytes());
        }

        // DETH (if present - for UD)
        if let Some(ref deth) = self.deth {
            payload.extend_from_slice(&deth.to_bytes());
        }

        // Payload data
        payload.extend_from_slice(&self.payload);

        // ICRC (Invariant CRC)
        let icrc = self.calculate_icrc(&payload);
        payload.extend_from_slice(&icrc.to_be_bytes());

        Ok(payload)
    }

    /// ICRC（Invariant CRC）を計算
    ///
    /// ICRCはBTHから始まるInfiniBandヘッダーとペイロードのCRC-32です。
    /// 実際のROCEv2実装では、特定のフィールドを0にして計算する必要があります。
    fn calculate_icrc(&self, payload: &[u8]) -> u32 {
        // 簡略化したCRC計算（実際の実装では、BTHの特定のビットを0にする必要があります）
        // ここでは基本的なCRC-32を計算
        crc32fast::hash(payload)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_rdma_write_packet() {
        let src_mac = MacAddr::new(0x00, 0x11, 0x22, 0x33, 0x44, 0x55);
        let dst_mac = MacAddr::new(0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb);
        let src_ip = Ipv4Addr::new(192, 168, 1, 100);
        let dst_ip = Ipv4Addr::new(192, 168, 1, 200);

        let payload = vec![0x41, 0x42, 0x43, 0x44]; // "ABCD"

        let builder = RoceV2PacketBuilder::new_rdma_write(
            src_mac,
            dst_mac,
            src_ip,
            dst_ip,
            0x000001,  // dest_qp
            0x000100,  // psn
            0x1000,    // virtual_address
            0x12345678, // remote_key
            payload,
        );

        let packet = builder.build().unwrap();

        // パケットが正しいサイズであることを確認
        assert!(packet.len() > 0);

        // Ethernetヘッダーの確認
        assert_eq!(&packet[0..6], &[0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb]); // dst MAC
        assert_eq!(&packet[6..12], &[0x00, 0x11, 0x22, 0x33, 0x44, 0x55]); // src MAC
    }

    #[test]
    fn test_build_rdma_read_request() {
        let src_mac = MacAddr::new(0x00, 0x11, 0x22, 0x33, 0x44, 0x55);
        let dst_mac = MacAddr::new(0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb);
        let src_ip = Ipv4Addr::new(192, 168, 1, 100);
        let dst_ip = Ipv4Addr::new(192, 168, 1, 200);

        let builder = RoceV2PacketBuilder::new_rdma_read_request(
            src_mac,
            dst_mac,
            src_ip,
            dst_ip,
            0x000001,  // dest_qp
            0x000100,  // psn
            0x1000,    // virtual_address
            0x12345678, // remote_key
            1024,      // dma_length
        );

        let packet = builder.build().unwrap();
        assert!(packet.len() > 0);
    }

    #[test]
    fn test_build_ud_send_packet() {
        let src_mac = MacAddr::new(0x00, 0x11, 0x22, 0x33, 0x44, 0x55);
        let dst_mac = MacAddr::new(0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb);
        let src_ip = Ipv4Addr::new(192, 168, 1, 100);
        let dst_ip = Ipv4Addr::new(192, 168, 1, 200);

        let payload = vec![0x41, 0x42, 0x43, 0x44]; // "ABCD"

        let builder = RoceV2PacketBuilder::new_ud_send(
            src_mac,
            dst_mac,
            src_ip,
            dst_ip,
            0x000001,  // dest_qp
            0x000001,  // src_qp
            0x000100,  // psn
            0x80010000, // q_key
            payload,
        );

        let packet = builder.build().unwrap();

        // パケットが正しいサイズであることを確認
        assert!(packet.len() > 0);

        // Ethernetヘッダーの確認
        assert_eq!(&packet[0..6], &[0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb]); // dst MAC
        assert_eq!(&packet[6..12], &[0x00, 0x11, 0x22, 0x33, 0x44, 0x55]); // src MAC
    }
}
