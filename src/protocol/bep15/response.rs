use super::ip::Ip;
use anyhow::{Result, bail};
use bytes::Buf;

pub struct ResponsePacket<R: Response> {
    pub transaction_id: u32,
    pub payload: R,
}

impl<R> Decode for ResponsePacket<R>
where
    R: Response,
{
    fn from_bytes(bytes: &mut impl Buf) -> Result<Self> {
        Ok(Self {
            transaction_id: bytes.try_get_u32()?,
            payload: R::from_bytes(bytes)?,
        })
    }
}

#[derive(Debug)]
pub struct Connect {
    pub connection_id: u64,
}

pub trait Decode: Sized {
    fn from_bytes(bytes: &mut impl Buf) -> Result<Self>;
}

pub trait Response: Decode {}

impl Decode for Connect {
    fn from_bytes(bytes: &mut impl Buf) -> Result<Self> {
        Ok(Self {
            connection_id: bytes.try_get_u64()?,
        })
    }
}

impl Response for Connect {}

pub struct Announce<A: Ip> {
    pub transaction_id: u32,
    pub interval: u32,
    pub leechers: u32,
    pub seeders: u32,
    pub addresses: Vec<(A, u16)>,
}

impl<A: Ip> Decode for Announce<A> {
    fn from_bytes(bytes: &mut impl Buf) -> Result<Self> {
        let transaction_id = bytes.try_get_u32()?;
        let interval = bytes.try_get_u32()?;
        let leechers = bytes.try_get_u32()?;
        let seeders = bytes.try_get_u32()?;

        let addresses_size = size_of::<A>() + size_of::<u16>();

        if !bytes.remaining().is_multiple_of(addresses_size) {
            bail!("corrupted response");
        }

        let addresses = bytes
            .chunk()
            .chunks(addresses_size)
            .map(|addr| {
                let ip = &addr[..size_of::<A>()];
                let port = &addr[size_of::<A>()..];

                let ip = A::from_bytes(ip)?;
                let port = u16::from_be_bytes(*port.as_array().unwrap());

                Ok((ip, port))
            })
            .collect::<Result<_>>()?;

        Ok(Self {
            transaction_id,
            interval,
            leechers,
            seeders,
            addresses,
        })
    }
}

impl<A: Ip> Response for Announce<A> {}

pub struct ScrapeData {
    pub seeders: u32,
    pub completed: u32,
    pub leechers: u32,
}

pub struct Scrape {
    pub data: Vec<ScrapeData>,
}

impl Decode for Scrape {
    fn from_bytes(bytes: &mut impl Buf) -> Result<Self> {
        // seeders + leechers + completed
        // 4 + 4 + 4 = 16 bytes
        const SCRAPE_DATA_SIZE: usize = size_of::<u32>() * 3;

        if !bytes.remaining().is_multiple_of(SCRAPE_DATA_SIZE) {
            bail!("malformed data!");
        }

        // let scrape_data_len = bytes.remaining() / SCRAPE_DATA_SIZE;
        // let data = (0..scrape_data_len)
        //     .map(|_| {
        //         Ok(ScrapeData {
        //             seeders: bytes.try_get_u32()?,
        //             completed: bytes.try_get_u32()?,
        //             leechers: bytes.try_get_u32()?,
        //         })
        //     })
        //     .collect::<Result<_>>()?;

        let data_pro = bytes
            .chunk()
            .as_chunks::<SCRAPE_DATA_SIZE>()
            .0
            .iter()
            .map(|chunk| {
                let chunk = &mut chunk.as_slice();
                Ok(ScrapeData {
                    seeders: chunk.get_u32(),
                    completed: chunk.get_u32(),
                    leechers: chunk.get_u32(),
                })
            })
            .collect::<Result<_>>()?;

        Ok(Self { data: data_pro })
    }
}

impl Response for Scrape {}

#[derive(Debug, Clone)]
pub struct Error {
    pub message: String,
}

impl Response for Error {}

impl Decode for Error {
    fn from_bytes(buf: &mut impl Buf) -> Result<Self> {
        Ok(Self {
            message: str::from_utf8(buf.chunk())?.into(),
        })
    }
}
