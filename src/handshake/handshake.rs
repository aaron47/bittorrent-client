use std::borrow::Cow;
use std::io::{Cursor, Read};
// use tokio::io::AsyncReadExt;
use anyhow::Result;
use byteorder::ReadBytesExt;

struct Handshake {
    p_str: Cow<'static, str>, // 19 bytes
    info_hash: [u8; 20],      // 20 bytes
    peer_id: [u8; 20],        // 20 bytes
}

impl Handshake {
    fn new(info_hash: [u8; 20], peer_id: [u8; 20]) -> Self {
        Handshake {
            p_str: "BitTorrent protocol".into(),
            info_hash,
            peer_id,
        }
    }

    // serialize entire handshake struct
    // + another 8 empty reserved bytes
    // = 67 bytes
    fn serialize(&self) -> Vec<u8> {
        // we need another 8 empty reserved bytes
        let p_str_len = self.p_str.len();
        let mut buf =
            Vec::with_capacity(p_str_len + self.info_hash.len() + self.peer_id.len() + 8 + 1);

        buf.push(p_str_len as u8);
        buf.extend_from_slice(self.p_str.as_bytes());
        buf.extend_from_slice(&[0; 8]);
        buf.extend_from_slice(&self.info_hash);
        buf.extend_from_slice(&self.peer_id);

        buf
    }

    fn parse(bytes: &[u8]) -> Result<Self> {
        let mut cursor = Cursor::new(bytes);
        let p_str_len = cursor.read_u8()? as usize;

        let mut p_str = vec![0; p_str_len];
        cursor.read_exact(&mut p_str)?;
        let p_str = String::from_utf8(p_str)?;

        let mut eight_reserved = [0; 8];
        cursor.read_exact(&mut eight_reserved)?;

        let mut info_hash = [0; 20];
        cursor.read_exact(&mut info_hash)?;

        let mut peer_id = [0; 20];
        cursor.read_exact(&mut peer_id)?;

        Ok(Handshake {
            p_str: Cow::from(p_str),
            info_hash,
            peer_id,
        })
    }
}

// async fn parse_handshake<R: AsyncReadExt>(reader: &mut R) {}
