use std::io::Read;
use byteorder::ReadBytesExt;
use bytes::Bytes;

pub enum Message {
    KeepAlive,
    Choke,
    Unchoke,
    Interested,
    NotInterested,
    Have {
        piece_index: u32,
    },
    Bitfield {
        bitfield: Option<Bytes>,
    },
    Request {
        index: u32,
        begin: u32,
        length: u32,
    },
    Piece {
        index: u32,
        begin: u32,
        block: Bytes,
    },
    Cancel {
        index: u32,
        begin: u32,
        length: u32,
    },
    Port {
        listen_port: u32,
    },
}

impl Message {

    fn read(buffer: &mut impl ReadBytesExt) -> Result<Self> {
        let length_prefix = buffer.read_u32()?;

        if length_prefix == 0 {
            return Ok(Message::KeepAlive);
        }

        let message_id = buffer.read_u8()?;

        let message = match message_id {
            0 => Message::Choke,
            1 => Message::Unchoke,
            2 => Message::Interested,
            3 => Message::NotInterested,
            4 => Message::Have {
                piece_index: buffer.read_u32()?
            },
            5 => Message::Bitfield {
                bitfield: 
            }
        }


        todo!()
    }

    fn write(&self) {

    }

}
