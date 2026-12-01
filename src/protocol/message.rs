use anyhow::{Result, bail};
use bytes::{Buf, BufMut, Bytes, BytesMut};
use serde::{Deserialize, Serialize};

pub enum Message {
    KeepAlive,
    Choke,
    Unchoke,
    Interested,
    NotInterested,
    Have { piece_index: u32 },
    Bitfield { bitfield: Bytes },
    Request { index: u32, begin: u32, length: u32 },
    Piece { index: u32, begin: u32, block: Bytes },
    Cancel { index: u32, begin: u32, length: u32 },
    Port { listen_port: u16 },
}

impl Message {
    pub const CHOKE: u8 = 0;
    pub const UNCHOKE: u8 = 1;
    pub const INTERESTED: u8 = 2;
    pub const NOT_INTERESTED: u8 = 3;
    pub const HAVE: u8 = 4;
    pub const BITFIELD: u8 = 5;
    pub const REQUEST: u8 = 6;
    pub const PIECE: u8 = 7;
    pub const CANCEL: u8 = 8;
    pub const PORT: u8 = 9;

    fn id(&self) -> Option<u8> {
        match &self {
            Message::KeepAlive => None,
            Message::Choke => Some(Self::CHOKE),
            Message::Unchoke => Some(Self::UNCHOKE),
            Message::Interested => Some(Self::INTERESTED),
            Message::NotInterested => Some(Self::NOT_INTERESTED),
            Message::Have { .. } => Some(Self::HAVE),
            Message::Bitfield { .. } => Some(Self::BITFIELD),
            Message::Request { .. } => Some(Self::REQUEST),
            Message::Piece { .. } => Some(Self::PIECE),
            Message::Cancel { .. } => Some(Self::CANCEL),
            Message::Port { .. } => Some(Self::PORT),
        }
    }

    fn len(&self) -> u32 {
        match self {
            Self::KeepAlive => 0,
            Self::Choke | Self::Unchoke | Self::Interested | Self::NotInterested => 1,
            Self::Have { .. } => 1 + 4,
            Self::Bitfield { bitfield } => 1 + bitfield.len() as u32,
            Self::Request { .. } | Self::Cancel { .. } => 1 + 4 + 4 + 4,
            Self::Piece { block, .. } => 1 + 4 + 4 + block.len() as u32,
            Self::Port { .. } => 1 + 2,
        }
    }

    fn read(mut buffer: Bytes) -> Result<Self> {
        let length_prefix: u32 = buffer.try_get_u32()?;

        if length_prefix == 0 {
            return Ok(Message::KeepAlive);
        }

        let message_id = buffer.try_get_u8()?;

        let message = match message_id {
            Self::CHOKE => Message::Choke,
            Self::UNCHOKE => Message::Unchoke,
            Self::INTERESTED => Message::Interested,
            Self::NOT_INTERESTED => Message::NotInterested,
            Self::HAVE => Message::Have {
                piece_index: buffer.try_get_u32()?,
            },
            Self::BITFIELD => Message::Bitfield {
                bitfield: core::mem::take(&mut buffer),
            },
            Self::REQUEST => Message::Request {
                index: buffer.try_get_u32()?,
                begin: buffer.try_get_u32()?,
                length: buffer.try_get_u32()?,
            },
            Self::PIECE => Message::Piece {
                index: buffer.try_get_u32()?,
                begin: buffer.try_get_u32()?,
                block: {
                    // piece: <len=0009+X><id=7><index><begin><block>
                    // The piece message is variable length, where X is the length of the block.
                    // len = 9 + x
                    // x = len - 9
                    core::mem::take(&mut buffer)
                },
            },
            Self::CANCEL => Message::Cancel {
                index: buffer.try_get_u32()?,
                begin: buffer.try_get_u32()?,
                length: buffer.try_get_u32()?,
            },
            Self::PORT => Message::Port {
                listen_port: buffer.try_get_u16()?,
            },
            _ => bail!("Invalid message, unable to read it."),
        };

        Ok(message)
    }

    pub fn write(&self, buf: &mut BytesMut) -> Result<()> {
        let Some(id) = &self.id() else {
            return Ok(());
        };

        buf.put_u8(*id);

        match self {
            Message::KeepAlive | Message::Choke | Message::Unchoke | Message::Interested | Message::NotInterested => {}
            Message::Have { piece_index } => {
                buf.put_u32(*piece_index);
            }
            Message::Bitfield { bitfield } => {
                buf.put_slice(bitfield);
            }
            Message::Request { index, begin, length } | Self::Cancel { index, begin, length } => {
                buf.put_u32(*index);
                buf.put_u32(*begin);
                buf.put_u32(*length);
            }
            Message::Piece { index, begin, block } => {
                buf.put_u32(*index);
                buf.put_u32(*begin);
                buf.put_slice(block);
            }
            Message::Port { listen_port } => {
                buf.put_u16(*listen_port);
            }
        }

        Ok(())
    }
}
