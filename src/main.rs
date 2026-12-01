pub mod handshake;
pub mod peer;
mod protocol;
pub mod torrent;

use crate::torrent::open;
use anyhow::{Context, Result};
use std::fs::File;

#[tokio::main]
async fn main() -> Result<()> {
    let mut file = File::open("./torrents/Fedora-Astronomy_KDE-Live-x86_64-45.torrent").context("failed to open torrent")?;

    let torrent = open(&mut file).context("failed to open torrent")?;

    println!("Tracker: {}", torrent.announce);
    println!("File name: {}", torrent.info.name);
    println!("Piece length: {} bytes", torrent.info.piece_length);
    println!("Number of pieces: {}", torrent.info.pieces.len() / 20);

    let peer_id: [u8; 20] = rand::random();
    let port: u16 = 6666;
    let peers = torrent.into_torrent_file()?.request_peers(&peer_id, port).await?;
    println!("PEERS: {peers:?}");

    Ok(())
}
