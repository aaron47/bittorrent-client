use std::fs::File;
use crate::torrent::TorrentFile;
use anyhow::{Context, bail, Result};
use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};
use std::io::Read;

#[derive(Serialize, Deserialize, Debug)]
pub struct BencodeInfo {
    #[serde(with = "serde_bytes")]
    pub pieces: Vec<u8>,
    #[serde(rename = "piece length")]
    pub piece_length: usize,
    pub length: usize,
    pub name: String,
}

impl BencodeInfo {
    fn hash(&self) -> Result<[u8; 20]> {
        let buf = serde_bencode::to_bytes(&self).context("failed to serialise")?;
        let mut hasher = Sha1::new();
        hasher.update(&buf);

        let hash: [u8; 20] = hasher.finalize().into();
        Ok(hash)
    }

    fn split_pieces_hash(&self) -> Result<Vec<[u8; 20]>> {
        const HASH_LEN: usize = 20;
        let buf = &self.pieces;

        if buf.len() != HASH_LEN {
            bail!("Received malformed pieces");
        }

        let num_hashes = buf.len() / HASH_LEN;
        let mut hashes: Vec<[u8; 20]> = Vec::with_capacity(num_hashes);

        for i in 0..num_hashes {
            let mut hash = [0u8; HASH_LEN];

            hash.copy_from_slice(&buf[i * HASH_LEN..(i + 1) * HASH_LEN]);

            hashes.push(hash);
        }

        Ok(hashes)
    }
}

#[derive(Serialize, Deserialize, Debug)]
pub struct BencodeTorrent {
    pub info: BencodeInfo,
    pub announce: String,
}

impl BencodeTorrent {
    fn into_torrent_file(self) -> Result<TorrentFile> {
        let info_hash = self.info.hash()?;
        let pieces_hash = self.info.split_pieces_hash()?;

        Ok(TorrentFile {
            announce: self.announce,
            info_hash,
            pieces_hash,
            pieces_length: self.info.piece_length,
            length: self.info.length,
            name: self.info.name,
        })
    }
}

pub fn open(r: &mut File) -> Result<BencodeTorrent> {
    let mut buf = Vec::new();
    r.read_to_end(&mut buf)
        .context("failed to read torrent stream")?;

    let bto: BencodeTorrent = serde_bencode::from_bytes(&buf).context("failed to parse torrent")?;

    Ok(bto)
}
