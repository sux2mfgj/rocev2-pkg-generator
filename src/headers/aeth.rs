
/// ACK Extended Transport Header (AETH)
///
/// AETHはACKパケットで使用される4バイトのヘッダーです。
///
/// ```
///  0                   1                   2                   3
///  0 1 2 3 4 5 6 7 8 9 0 1 2 3 4 5 6 7 8 9 0 1 2 3 4 5 6 7 8 9 0 1
/// +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
/// |Syndrome|      MSN (Message Sequence Number, 24 bits)          |
/// +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
/// ```
#[derive(Debug, Clone)]
pub struct Aeth {
    /// Syndrome (8 bits)
    /// ACKの種類やエラー情報を示す
    pub syndrome: AethSyndrome,

    /// Message Sequence Number (24 bits)
    /// 最後に受信した正常なメッセージのシーケンス番号
    pub msn: u32,
}

/// AETH Syndrome値
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AethSyndrome {
    /// ACK (正常受信)
    /// 値: 0-31 (クレジット数を含む)
    Ack(u8),

    /// RNR NAK (Receiver Not Ready)
    /// 値: 32-63 (タイムアウト値を含む)
    RnrNak(u8),

    /// NAK (Negative Acknowledgment)
    Nak(NakCode),

    /// Reserved
    Reserved(u8),
}

/// NAK Codes
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum NakCode {
    /// Sequence Error (PSNが期待値と異なる)
    PsnSequenceError = 0x60,

    /// Invalid Request (不正なリクエスト)
    InvalidRequest = 0x61,

    /// Remote Access Error (リモートアクセスエラー)
    RemoteAccessError = 0x62,

    /// Remote Operational Error (リモート操作エラー)
    RemoteOperationalError = 0x63,

    /// Invalid RD Request (無効なRDリクエスト)
    InvalidRdRequest = 0x64,
}

impl Aeth {
    pub const SIZE: usize = 4;

    /// 新しいAETHを作成 (ACK)
    pub fn new_ack(credit: u8, msn: u32) -> Self {
        Self {
            syndrome: AethSyndrome::Ack(credit & 0x1F), // 5ビットにマスク
            msn: msn & 0xFFFFFF, // 24ビットにマスク
        }
    }

    /// 新しいAETHを作成 (NAK)
    pub fn new_nak(nak_code: NakCode, msn: u32) -> Self {
        Self {
            syndrome: AethSyndrome::Nak(nak_code),
            msn: msn & 0xFFFFFF,
        }
    }

    /// 新しいAETHを作成 (RNR NAK)
    pub fn new_rnr_nak(timeout: u8, msn: u32) -> Self {
        Self {
            syndrome: AethSyndrome::RnrNak(timeout & 0x1F),
            msn: msn & 0xFFFFFF,
        }
    }

    /// AETHをバイト列にシリアライズ
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(Self::SIZE);

        // Byte 0: Syndrome
        let syndrome_byte = match self.syndrome {
            AethSyndrome::Ack(credit) => credit & 0x1F,
            AethSyndrome::RnrNak(timeout) => 0x20 | (timeout & 0x1F),
            AethSyndrome::Nak(code) => code as u8,
            AethSyndrome::Reserved(val) => val,
        };
        buf.push(syndrome_byte);

        // Bytes 1-3: MSN (24 bits)
        let msn_bytes = (self.msn & 0xFFFFFF).to_be_bytes();
        buf.push(msn_bytes[1]);
        buf.push(msn_bytes[2]);
        buf.push(msn_bytes[3]);

        buf
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_aeth_size() {
        let aeth = Aeth::new_ack(31, 0x000100);
        assert_eq!(aeth.to_bytes().len(), Aeth::SIZE);
    }

    #[test]
    fn test_aeth_ack() {
        let aeth = Aeth::new_ack(15, 0x000100);
        let bytes = aeth.to_bytes();

        // Syndrome: ACK with credit 15
        assert_eq!(bytes[0], 0x0F);

        // MSN: 0x000100
        assert_eq!(bytes[1], 0x00);
        assert_eq!(bytes[2], 0x01);
        assert_eq!(bytes[3], 0x00);
    }

    #[test]
    fn test_aeth_nak() {
        let aeth = Aeth::new_nak(NakCode::PsnSequenceError, 0x000100);
        let bytes = aeth.to_bytes();

        // Syndrome: NAK PSN Sequence Error
        assert_eq!(bytes[0], NakCode::PsnSequenceError as u8);
    }
}
