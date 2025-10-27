# ROCEv2 Packet Generator

A tool of packet generator for ROCEv2 instead of RDMA NIC.

## Usage

### List Available Network Interfaces

```bash
./target/release/rocev2-pkt-generator list-interfaces
```

### Send RDMA WRITE Packet

```bash
sudo ./target/release/rocev2-pkt-generator rdma-write \
  --src-mac 00:11:22:33:44:55 \
  --dst-mac 66:77:88:99:aa:bb \
  --src-ip 192.168.1.100 \
  --dst-ip 192.168.1.200 \
  --interface eth0 \
  --dest-qp 1 \
  --psn 256 \
  --virtual-address 4096 \
  --remote-key 305419896 \
  --payload 41424344
```

### Send RDMA READ Request

```bash
sudo ./target/release/rocev2-pkt-generator rdma-read \
  --src-mac 00:11:22:33:44:55 \
  --dst-mac 66:77:88:99:aa:bb \
  --src-ip 192.168.1.100 \
  --dst-ip 192.168.1.200 \
  --interface eth0 \
  --dest-qp 1 \
  --psn 256 \
  --virtual-address 4096 \
  --remote-key 305419896 \
  --dma-length 1024
```

### Send UD (Unreliable Datagram) SEND Packet

```bash
sudo ./target/release/rocev2-pkt-generator ud-send \
  --src-mac 00:11:22:33:44:55 \
  --dst-mac 66:77:88:99:aa:bb \
  --src-ip 192.168.1.100 \
  --dst-ip 192.168.1.200 \
  --interface eth0 \
  --dest-qp 1 \
  --src-qp 1 \
  --psn 256 \
  --q-key 2147549184 \
  --payload 41424344
```

## References

- InfiniBand Architecture Specification Volume 1 Release 1.4
- IBTA RoCE v2 Specification
