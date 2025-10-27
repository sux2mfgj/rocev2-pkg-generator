
/// InfiniBand Base Transport Header (BTH)
///
/// BTHは全てのInfiniBandパケットに含まれる12バイトのヘッダーです。
///
/// ```
///  0                   1                   2                   3
///  0 1 2 3 4 5 6 7 8 9 0 1 2 3 4 5 6 7 8 9 0 1 2 3 4 5 6 7 8 9 0 1
/// +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
/// |  OpCode |S|M|P|R| Rsvd  | Ver |         Partition Key         |
/// +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
/// |F|B|     Rsvd    |          Destination QP (24 bits)           |
/// +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
/// |A|      Rsvd     |       PSN (Packet Sequence Number)          |
/// +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
/// ```
#[derive(Debug, Clone)]
pub struct Bth {
    /// Operation Code (8 bits)
    pub opcode: OpCode,

    /// Solicited Event (1 bit)
    pub solicited: bool,

    /// Migration Request (1 bit)
    pub mig_req: bool,

    /// Pad Count (2 bits): ペイロードの末尾のパディングバイト数
    pub pad_count: u8,

    /// Transport Header Version (4 bits)
    pub version: u8,

    /// Partition Key (16 bits)
    pub partition_key: u16,

    /// FECN (Forward Explicit Congestion Notification, 1 bit)
    pub fecn: bool,

    /// BECN (Backward Explicit Congestion Notification, 1 bit)
    pub becn: bool,

    /// Destination Queue Pair Number (24 bits)
    pub dest_qp: u32,

    /// Acknowledge Request (1 bit)
    pub ack_req: bool,

    /// Packet Sequence Number (24 bits)
    pub psn: u32,
}

/// InfiniBand Operation Codes
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum OpCode {
    // RC (Reliable Connection) operations
    SendFirst = 0x00,
    SendMiddle = 0x01,
    SendLast = 0x02,
    SendLastWithImmediate = 0x03,
    SendOnly = 0x04,
    SendOnlyWithImmediate = 0x05,
    RdmaWriteFirst = 0x06,
    RdmaWriteMiddle = 0x07,
    RdmaWriteLast = 0x08,
    RdmaWriteLastWithImmediate = 0x09,
    RdmaWriteOnly = 0x0A,
    RdmaWriteOnlyWithImmediate = 0x0B,
    RdmaReadRequest = 0x0C,
    RdmaReadResponseFirst = 0x0D,
    RdmaReadResponseMiddle = 0x0E,
    RdmaReadResponseLast = 0x0F,
    RdmaReadResponseOnly = 0x10,
    Acknowledge = 0x11,
    AtomicAcknowledge = 0x12,
    CompareSwap = 0x13,
    FetchAdd = 0x14,

    // UD (Unreliable Datagram) operations
    SendOnlyUD = 0x64,
    SendOnlyWithImmediateUD = 0x65,
}

impl Bth {
    pub const SIZE: usize = 12;

    /// 新しいBTHを作成
    pub fn new(opcode: OpCode, dest_qp: u32, psn: u32) -> Self {
        Self {
            opcode,
            solicited: false,
            mig_req: false,
            pad_count: 0,
            version: 0, // ROCEv2では通常0
            partition_key: 0xFFFF, // デフォルトパーティション
            fecn: false,
            becn: false,
            dest_qp: dest_qp & 0xFFFFFF, // 24ビットにマスク
            ack_req: false,
            psn: psn & 0xFFFFFF, // 24ビットにマスク
        }
    }

    /// BTHをバイト列にシリアライズ
    ///
    /// BTHは3つの32ビットワード（合計12バイト）で構成されます：
    /// - Word 1: OpCode, Flags, Version, Partition Key
    /// - Word 2: FECN/BECN, Destination QP
    /// - Word 3: Ack Req, PSN
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(Self::SIZE);

        // First 32-bit word (4 bytes)
        // Byte 0: OpCode
        buf.push(self.opcode as u8);

        // Byte 1: S(1) M(1) P(2) R(1) Rsvd(3)
        let byte1 = ((self.solicited as u8) << 7)
            | ((self.mig_req as u8) << 6)
            | ((self.pad_count & 0x03) << 4);
        buf.push(byte1);

        // Byte 2: Ver(4) PKey[15:12](4)
        let byte2 = ((self.version & 0x0F) << 4) | ((self.partition_key >> 12) & 0x0F) as u8;
        buf.push(byte2);

        // Byte 3: PKey[11:4]
        let byte3 = ((self.partition_key >> 4) & 0xFF) as u8;
        buf.push(byte3);

        // Second 32-bit word (4 bytes)
        // Byte 4: PKey[3:0](4) Rsvd(2) F(1) B(1)
        let byte4 = (((self.partition_key & 0x0F) << 4) as u8)
            | ((self.fecn as u8) << 1)
            | (self.becn as u8);
        buf.push(byte4);

        // Bytes 5-7: Destination QP (24 bits)
        let dest_qp_bytes = (self.dest_qp & 0xFFFFFF).to_be_bytes();
        buf.push(dest_qp_bytes[1]);
        buf.push(dest_qp_bytes[2]);
        buf.push(dest_qp_bytes[3]);

        // Third 32-bit word (4 bytes)
        // Byte 8: A(1) Rsvd(7)
        let byte8 = (self.ack_req as u8) << 7;
        buf.push(byte8);

        // Bytes 9-11: PSN (24 bits)
        let psn_bytes = (self.psn & 0xFFFFFF).to_be_bytes();
        buf.push(psn_bytes[1]);
        buf.push(psn_bytes[2]);
        buf.push(psn_bytes[3]);

        buf
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bth_size() {
        let bth = Bth::new(OpCode::RdmaWriteOnly, 0x000001, 0x000100);
        assert_eq!(bth.to_bytes().len(), Bth::SIZE);
    }

    #[test]
    fn test_bth_opcode() {
        let bth = Bth::new(OpCode::RdmaWriteOnly, 0x000001, 0x000100);
        let bytes = bth.to_bytes();
        assert_eq!(bytes[0], OpCode::RdmaWriteOnly as u8);
    }

    #[test]
    fn test_bth_dest_qp_mask() {
        let bth = Bth::new(OpCode::RdmaWriteOnly, 0xFF000001, 0x000100);
        // 24ビットにマスクされることを確認
        assert_eq!(bth.dest_qp, 0x000001);
    }
}
