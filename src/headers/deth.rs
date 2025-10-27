/// Datagram Extended Transport Header (DETH)
///
/// DETHはUDトランスポートで使用される8バイトのヘッダーです。
///
/// ```
///  0                   1                   2                   3
///  0 1 2 3 4 5 6 7 8 9 0 1 2 3 4 5 6 7 8 9 0 1 2 3 4 5 6 7 8 9 0 1
/// +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
/// |                           Q_Key                               |
/// +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
/// |  Reserved     |            Source QP (24 bits)                |
/// +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
/// ```
#[derive(Debug, Clone)]
pub struct Deth {
    /// Queue Key (32 bits)
    pub q_key: u32,

    /// Source Queue Pair Number (24 bits)
    pub source_qp: u32,
}

impl Deth {
    pub const SIZE: usize = 8;

    /// 新しいDETHを作成
    pub fn new(q_key: u32, source_qp: u32) -> Self {
        Self {
            q_key,
            source_qp: source_qp & 0xFFFFFF, // 24ビットにマスク
        }
    }

    /// DETHをバイト列にシリアライズ
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(Self::SIZE);

        // Q_Key (32 bits)
        buf.extend_from_slice(&self.q_key.to_be_bytes());

        // Reserved (8 bits) + Source QP (24 bits)
        let src_qp_bytes = (self.source_qp & 0xFFFFFF).to_be_bytes();
        buf.push(0); // Reserved
        buf.push(src_qp_bytes[1]);
        buf.push(src_qp_bytes[2]);
        buf.push(src_qp_bytes[3]);

        buf
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deth_size() {
        let deth = Deth::new(0x80010000, 0x000001);
        assert_eq!(deth.to_bytes().len(), Deth::SIZE);
    }

    #[test]
    fn test_deth_serialization() {
        let deth = Deth::new(0x80010000, 0x000001);
        let bytes = deth.to_bytes();

        // Q_Key
        assert_eq!(bytes[0..4], [0x80, 0x01, 0x00, 0x00]);

        // Reserved + Source QP
        assert_eq!(bytes[4], 0x00); // Reserved
        assert_eq!(bytes[5..8], [0x00, 0x00, 0x01]); // Source QP
    }

    #[test]
    fn test_deth_source_qp_mask() {
        let deth = Deth::new(0x80010000, 0xFF000001);
        // 24ビットにマスクされることを確認
        assert_eq!(deth.source_qp, 0x000001);
    }
}
