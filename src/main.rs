mod cli;
mod headers;
mod packet;
mod sender;

use anyhow::Result;
use clap::Parser;
use cli::{parse_hex_payload, parse_mac_address, Cli, Commands};
use packet::RoceV2PacketBuilder;
use sender::PacketSender;

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::ListInterfaces => {
            println!("Available network interfaces:");
            for iface in PacketSender::list_interfaces() {
                println!("  {}", iface);
            }
        }

        Commands::RdmaWrite {
            src_mac,
            dst_mac,
            src_ip,
            dst_ip,
            interface,
            dest_qp,
            psn,
            virtual_address,
            remote_key,
            payload,
            count,
            interval_ms,
        } => {
            // パラメータをパース
            let src_mac = parse_mac_address(&src_mac)?;
            let dst_mac = parse_mac_address(&dst_mac)?;
            let payload_bytes = parse_hex_payload(&payload)?;

            println!("Generating RDMA WRITE packet...");
            println!("  Source MAC:       {}", src_mac);
            println!("  Destination MAC:  {}", dst_mac);
            println!("  Source IP:        {}", src_ip);
            println!("  Destination IP:   {}", dst_ip);
            println!("  Interface:        {}", interface);
            println!("  Dest QP:          0x{:06x}", dest_qp & 0xFFFFFF);
            println!("  PSN:              0x{:06x}", psn & 0xFFFFFF);
            println!("  Virtual Address:  0x{:016x}", virtual_address);
            println!("  Remote Key:       0x{:08x}", remote_key);
            println!("  Payload:          {} bytes", payload_bytes.len());
            println!("  Count:            {}", count);
            if count > 1 {
                println!("  Interval:         {} ms", interval_ms);
            }

            // パケットを生成
            let builder = RoceV2PacketBuilder::new_rdma_write(
                src_mac,
                dst_mac,
                src_ip,
                dst_ip,
                dest_qp,
                psn,
                virtual_address,
                remote_key,
                payload_bytes,
            );

            let packet = builder.build()?;
            println!("\nPacket generated successfully ({} bytes)", packet.len());

            // パケットを送信
            let sender = PacketSender::new(&interface)?;
            println!("\nSending packet(s)...");

            if count == 1 {
                sender.send(&packet)?;
                println!("Packet sent successfully!");
            } else {
                sender.send_multiple(&packet, count, interval_ms)?;
                println!("{} packets sent successfully!", count);
            }
        }

        Commands::RdmaRead {
            src_mac,
            dst_mac,
            src_ip,
            dst_ip,
            interface,
            dest_qp,
            psn,
            virtual_address,
            remote_key,
            dma_length,
            count,
            interval_ms,
        } => {
            // パラメータをパース
            let src_mac = parse_mac_address(&src_mac)?;
            let dst_mac = parse_mac_address(&dst_mac)?;

            println!("Generating RDMA READ request packet...");
            println!("  Source MAC:       {}", src_mac);
            println!("  Destination MAC:  {}", dst_mac);
            println!("  Source IP:        {}", src_ip);
            println!("  Destination IP:   {}", dst_ip);
            println!("  Interface:        {}", interface);
            println!("  Dest QP:          0x{:06x}", dest_qp & 0xFFFFFF);
            println!("  PSN:              0x{:06x}", psn & 0xFFFFFF);
            println!("  Virtual Address:  0x{:016x}", virtual_address);
            println!("  Remote Key:       0x{:08x}", remote_key);
            println!("  DMA Length:       {} bytes", dma_length);
            println!("  Count:            {}", count);
            if count > 1 {
                println!("  Interval:         {} ms", interval_ms);
            }

            // パケットを生成
            let builder = RoceV2PacketBuilder::new_rdma_read_request(
                src_mac,
                dst_mac,
                src_ip,
                dst_ip,
                dest_qp,
                psn,
                virtual_address,
                remote_key,
                dma_length,
            );

            let packet = builder.build()?;
            println!("\nPacket generated successfully ({} bytes)", packet.len());

            // パケットを送信
            let sender = PacketSender::new(&interface)?;
            println!("\nSending packet(s)...");

            if count == 1 {
                sender.send(&packet)?;
                println!("Packet sent successfully!");
            } else {
                sender.send_multiple(&packet, count, interval_ms)?;
                println!("{} packets sent successfully!", count);
            }
        }

        Commands::UdSend {
            src_mac,
            dst_mac,
            src_ip,
            dst_ip,
            interface,
            dest_qp,
            src_qp,
            psn,
            q_key,
            payload,
            count,
            interval_ms,
        } => {
            // パラメータをパース
            let src_mac = parse_mac_address(&src_mac)?;
            let dst_mac = parse_mac_address(&dst_mac)?;
            let payload_bytes = parse_hex_payload(&payload)?;

            println!("Generating UD SEND packet...");
            println!("  Source MAC:       {}", src_mac);
            println!("  Destination MAC:  {}", dst_mac);
            println!("  Source IP:        {}", src_ip);
            println!("  Destination IP:   {}", dst_ip);
            println!("  Interface:        {}", interface);
            println!("  Dest QP:          0x{:06x}", dest_qp & 0xFFFFFF);
            println!("  Src QP:           0x{:06x}", src_qp & 0xFFFFFF);
            println!("  PSN:              0x{:06x}", psn & 0xFFFFFF);
            println!("  Q_Key:            0x{:08x}", q_key);
            println!("  Payload:          {} bytes", payload_bytes.len());
            println!("  Count:            {}", count);
            if count > 1 {
                println!("  Interval:         {} ms", interval_ms);
            }

            // パケットを生成
            let builder = RoceV2PacketBuilder::new_ud_send(
                src_mac,
                dst_mac,
                src_ip,
                dst_ip,
                dest_qp,
                src_qp,
                psn,
                q_key,
                payload_bytes,
            );

            let packet = builder.build()?;
            println!("\nPacket generated successfully ({} bytes)", packet.len());

            // パケットを送信
            let sender = PacketSender::new(&interface)?;
            println!("\nSending packet(s)...");

            if count == 1 {
                sender.send(&packet)?;
                println!("Packet sent successfully!");
            } else {
                sender.send_multiple(&packet, count, interval_ms)?;
                println!("{} packets sent successfully!", count);
            }
        }
    }

    Ok(())
}
