use byteorder::{BigEndian, WriteBytesExt};

/// RDMA Extended Transport Header (RETH)
///
/// RETHはRDMA WriteおよびRDMA Read Requestパケットで使用される16バイトのヘッダーです。
///
/// ```
///  0                   1                   2                   3
///  0 1 2 3 4 5 6 7 8 9 0 1 2 3 4 5 6 7 8 9 0 1 2 3 4 5 6 7 8 9 0 1
/// +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
/// |                      Virtual Address (64 bits)                 |
/// |                                                                 |
/// +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
/// |                      Remote Key (32 bits)                      |
/// +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
/// |                      DMA Length (32 bits)                      |
/// +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
/// ```
#[derive(Debug, Clone)]
pub struct Reth {
    /// Virtual Address (64 bits)
    /// リモートメモリの仮想アドレス
    pub virtual_address: u64,

    /// Remote Key (32 bits)
    /// リモートメモリ領域へのアクセスキー
    pub remote_key: u32,

    /// DMA Length (32 bits)
    /// 転送するデータのバイト長
    pub dma_length: u32,
}

impl Reth {
    pub const SIZE: usize = 16;

    /// 新しいRETHを作成
    pub fn new(virtual_address: u64, remote_key: u32, dma_length: u32) -> Self {
        Self {
            virtual_address,
            remote_key,
            dma_length,
        }
    }

    /// RETHをバイト列にシリアライズ
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(Self::SIZE);

        // Bytes 0-7: Virtual Address (64 bits)
        buf.write_u64::<BigEndian>(self.virtual_address).unwrap();

        // Bytes 8-11: Remote Key (32 bits)
        buf.write_u32::<BigEndian>(self.remote_key).unwrap();

        // Bytes 12-15: DMA Length (32 bits)
        buf.write_u32::<BigEndian>(self.dma_length).unwrap();

        buf
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reth_size() {
        let reth = Reth::new(0x1000, 0x12345678, 1024);
        assert_eq!(reth.to_bytes().len(), Reth::SIZE);
    }

    #[test]
    fn test_reth_serialization() {
        let reth = Reth::new(0x0000_0000_0000_1000, 0x12345678, 1024);
        let bytes = reth.to_bytes();

        // Virtual Address check
        assert_eq!(bytes[0..8], [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x00]);

        // Remote Key check
        assert_eq!(bytes[8..12], [0x12, 0x34, 0x56, 0x78]);

        // DMA Length check (1024 = 0x400)
        assert_eq!(bytes[12..16], [0x00, 0x00, 0x04, 0x00]);
    }
}
