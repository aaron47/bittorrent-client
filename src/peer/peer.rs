use anyhow::{Context, Result, bail};
use std::net::Ipv4Addr;

pub struct Peer {
    ip: Ipv4Addr,
    port: u16,
}

impl Peer {
    // unmarshal the ip address and port from the first 4, and last 2 bytes respectfully from peers_bin.
    fn unmarshal_noob(peers_bin: Vec<u8>) -> Result<Vec<Self>> {
        const PEER_SIZE: usize = 6;

        if peers_bin.len() % PEER_SIZE != 0 {
            bail!("Received malformed peers of length {}", peers_bin.len());
        }

        let peer_num = peers_bin.len() / PEER_SIZE;
        let mut peers: Vec<Peer> = Vec::with_capacity(peer_num);

        for i in 0..peer_num {
            let offset = i * PEER_SIZE;

            let ip_bytes: [u8; 4] = peers_bin[offset..offset + 4]
                .try_into()
                .context("Failed to parse ip from first four bytes")?;

            let port_bytes: [u8; 2] = peers_bin[offset + 4..offset + 6]
                .try_into()
                .context("Failed to parse second four bytes")?;

            let ip = Ipv4Addr::from(ip_bytes);
            let port = u16::from_be_bytes(port_bytes);

            peers.push(Peer { ip, port })
        }

        Ok(peers)
    }

    fn unmarshal_pro(peers_bin: impl AsRef<[u8]>) -> Result<Vec<Self>> {
        let peers_bin = peers_bin.as_ref();

        const PEER_SIZE: usize = 6;

        if peers_bin.len() % PEER_SIZE != 0 {
            bail!("MALFORMED PEERS BINARY :D");
        }

        Ok(peers_bin
            .as_chunks::<PEER_SIZE>()
            .0
            .iter()
            .map(|&chunk| {
                let [port_bytes @ .., port_high, port_low] = chunk;

                // let ip_bytes = &chunk[..4];
                // let port_bytes = &chunk[4..];

                Peer {
                    ip: Ipv4Addr::from(port_bytes),
                    port: u16::from_be_bytes([port_high, port_low]),
                }
            })
            .collect()
        )
    }
}
