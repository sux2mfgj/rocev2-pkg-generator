use byteorder::{BigEndian, WriteBytesExt};

/// Global Routing Header (GRH)
///
/// GRHはUDトランスポートで使用される40バイトのヘッダーです。
///
/// ```
///  0                   1                   2                   3
///  0 1 2 3 4 5 6 7 8 9 0 1 2 3 4 5 6 7 8 9 0 1 2 3 4 5 6 7 8 9 0 1
/// +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
/// |IPVer| TClass  |             Flow Label                        |
/// +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
/// |          PayLen               |  NxtHdr       |   HopLmt      |
/// +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
/// |                                                                 |
/// +                         Source GID (128 bits)                  +
/// |                                                                 |
/// +                                                                 +
/// |                                                                 |
/// +                                                                 +
/// |                                                                 |
/// +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
/// |                                                                 |
/// +                      Destination GID (128 bits)                +
/// |                                                                 |
/// +                                                                 +
/// |                                                                 |
/// +                                                                 +
/// |                                                                 |
/// +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
/// ```
#[derive(Debug, Clone)]
pub struct Grh {
    /// IP Version (4 bits) - 通常6
    pub ip_version: u8,

    /// Traffic Class (8 bits)
    pub traffic_class: u8,

    /// Flow Label (20 bits)
    pub flow_label: u32,

    /// Payload Length (16 bits) - GRH後続のバイト数
    pub payload_length: u16,

    /// Next Header (8 bits) - 通常0x1B (InfiniBand)
    pub next_header: u8,

    /// Hop Limit (8 bits)
    pub hop_limit: u8,

    /// Source GID (128 bits / 16 bytes)
    pub source_gid: [u8; 16],

    /// Destination GID (128 bits / 16 bytes)
    pub destination_gid: [u8; 16],
}

impl Grh {
    pub const SIZE: usize = 40;
    pub const NEXT_HEADER_IB: u8 = 0x1B;

    /// 新しいGRHを作成
    pub fn new(source_gid: [u8; 16], destination_gid: [u8; 16], payload_length: u16) -> Self {
        Self {
            ip_version: 6,
            traffic_class: 0,
            flow_label: 0,
            payload_length,
            next_header: Self::NEXT_HEADER_IB,
            hop_limit: 64,
            source_gid,
            destination_gid,
        }
    }

    /// IPv4アドレスからGIDを生成
    ///
    /// ROCEv2では、IPv4アドレスをGIDに変換する際に、
    /// IPv4-mapped IPv6アドレス形式を使用します：
    /// 0x0000:0000:0000:0000:0000:FFFF:xxxx:xxxx
    pub fn ipv4_to_gid(ipv4: &std::net::Ipv4Addr) -> [u8; 16] {
        let mut gid = [0u8; 16];
        // IPv4-mapped IPv6アドレス形式
        gid[10] = 0xFF;
        gid[11] = 0xFF;
        gid[12..16].copy_from_slice(&ipv4.octets());
        gid
    }

    /// GRHをバイト列にシリアライズ
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(Self::SIZE);

        // First 32-bit word: IPVer(4) TClass(8) FlowLabel(20)
        let word1 = ((self.ip_version as u32 & 0x0F) << 28)
            | ((self.traffic_class as u32 & 0xFF) << 20)
            | (self.flow_label & 0xFFFFF);
        buf.write_u32::<BigEndian>(word1).unwrap();

        // Second 32-bit word: PayLen(16) NxtHdr(8) HopLmt(8)
        buf.write_u16::<BigEndian>(self.payload_length).unwrap();
        buf.push(self.next_header);
        buf.push(self.hop_limit);

        // Source GID (128 bits / 16 bytes)
        buf.extend_from_slice(&self.source_gid);

        // Destination GID (128 bits / 16 bytes)
        buf.extend_from_slice(&self.destination_gid);

        buf
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;

    #[test]
    fn test_grh_size() {
        let src_gid = Grh::ipv4_to_gid(&Ipv4Addr::new(192, 168, 1, 100));
        let dst_gid = Grh::ipv4_to_gid(&Ipv4Addr::new(192, 168, 1, 200));
        let grh = Grh::new(src_gid, dst_gid, 100);
        assert_eq!(grh.to_bytes().len(), Grh::SIZE);
    }

    #[test]
    fn test_ipv4_to_gid() {
        let ip = Ipv4Addr::new(192, 168, 1, 100);
        let gid = Grh::ipv4_to_gid(&ip);

        // IPv4-mapped IPv6アドレス形式を確認
        assert_eq!(gid[10], 0xFF);
        assert_eq!(gid[11], 0xFF);
        assert_eq!(gid[12], 192);
        assert_eq!(gid[13], 168);
        assert_eq!(gid[14], 1);
        assert_eq!(gid[15], 100);
    }

    #[test]
    fn test_grh_serialization() {
        let src_gid = [0u8; 16];
        let dst_gid = [1u8; 16];
        let grh = Grh::new(src_gid, dst_gid, 64);
        let bytes = grh.to_bytes();

        // IP Version should be 6
        assert_eq!(bytes[0] >> 4, 6);

        // Payload Length
        assert_eq!(u16::from_be_bytes([bytes[4], bytes[5]]), 64);

        // Next Header should be 0x1B
        assert_eq!(bytes[6], 0x1B);

        // Hop Limit
        assert_eq!(bytes[7], 64);
    }
}
