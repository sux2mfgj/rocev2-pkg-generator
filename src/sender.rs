use anyhow::{Context, Result};
use pnet::datalink::{self, Channel, NetworkInterface};

/// パケット送信機能を提供する構造体
pub struct PacketSender {
    interface: NetworkInterface,
}

impl PacketSender {
    /// 新しいPacketSenderを作成
    ///
    /// # Arguments
    /// * `interface_name` - 使用するネットワークインターフェース名
    pub fn new(interface_name: &str) -> Result<Self> {
        let interfaces = datalink::interfaces();
        let interface = interfaces
            .into_iter()
            .find(|iface| iface.name == interface_name)
            .context(format!("Interface '{}' not found", interface_name))?;

        Ok(Self { interface })
    }

    /// パケットを送信
    ///
    /// # Arguments
    /// * `packet` - 送信するパケットのバイト列
    pub fn send(&self, packet: &[u8]) -> Result<()> {
        // Layer 2のチャネルを開く
        let (mut tx, _) = match datalink::channel(&self.interface, Default::default()) {
            Ok(Channel::Ethernet(tx, rx)) => (tx, rx),
            Ok(_) => anyhow::bail!("Unsupported channel type"),
            Err(e) => anyhow::bail!("Failed to create channel: {}", e),
        };

        // パケットを送信
        tx.send_to(packet, None)
            .context("Failed to send packet")?
            .context("Send operation returned None")?;

        Ok(())
    }

    /// 複数のパケットを連続して送信
    ///
    /// # Arguments
    /// * `packet` - 送信するパケットのバイト列
    /// * `count` - 送信回数
    /// * `interval_ms` - パケット間の間隔（ミリ秒）
    pub fn send_multiple(
        &self,
        packet: &[u8],
        count: usize,
        interval_ms: u64,
    ) -> Result<()> {
        use std::thread;
        use std::time::Duration;

        // Layer 2のチャネルを開く
        let (mut tx, _) = match datalink::channel(&self.interface, Default::default()) {
            Ok(Channel::Ethernet(tx, rx)) => (tx, rx),
            Ok(_) => anyhow::bail!("Unsupported channel type"),
            Err(e) => anyhow::bail!("Failed to create channel: {}", e),
        };

        for i in 0..count {
            // パケットを送信
            tx.send_to(packet, None)
                .context(format!("Failed to send packet #{}", i + 1))?
                .context("Send operation returned None")?;

            // 最後のパケットでなければ待機
            if i < count - 1 && interval_ms > 0 {
                thread::sleep(Duration::from_millis(interval_ms));
            }
        }

        Ok(())
    }

    /// 使用可能なネットワークインターフェースの一覧を取得
    pub fn list_interfaces() -> Vec<String> {
        datalink::interfaces()
            .into_iter()
            .map(|iface| {
                let mac = if let Some(mac) = iface.mac {
                    format!("{}", mac)
                } else {
                    "N/A".to_string()
                };
                format!("{} (MAC: {})", iface.name, mac)
            })
            .collect()
    }

    /// 指定したインターフェースのMACアドレスを取得
    pub fn get_mac_address(interface_name: &str) -> Result<pnet::util::MacAddr> {
        let interfaces = datalink::interfaces();
        let interface = interfaces
            .into_iter()
            .find(|iface| iface.name == interface_name)
            .context(format!("Interface '{}' not found", interface_name))?;

        interface
            .mac
            .context("Interface does not have a MAC address")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_list_interfaces() {
        let interfaces = PacketSender::list_interfaces();
        // 少なくともloopbackインターフェースは存在するはず
        assert!(!interfaces.is_empty());
    }

    #[test]
    fn test_get_interface() {
        // loopbackインターフェースは通常"lo"という名前で存在する
        let result = PacketSender::new("lo");
        // loがない環境もあるかもしれないので、エラーでも成功でもOK
        assert!(result.is_ok() || result.is_err());
    }
}
