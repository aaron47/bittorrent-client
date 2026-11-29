pub mod peer;
pub mod torrent;
pub mod handshake;
mod protocol;

use crate::torrent::open;
use anyhow::{Context, Result};
use std::fs::File;

#[tokio::main]
async fn main() -> Result<()> {
    let mut file = File::open("./torrents/debian-13.8.0-amd64-netinst.iso.torrent")
        .context("failed to open torrent")?;

    let torrent = open(&mut file).context("failed to open torrent")?;

    println!("Tracker: {}", torrent.announce);
    println!("File name: {}", torrent.info.name);
    println!("Total size: {} bytes", torrent.info.length);
    println!("Piece length: {} bytes", torrent.info.piece_length);
    println!("Number of pieces: {}", torrent.info.pieces.len() / 20);

    Ok(())
}
