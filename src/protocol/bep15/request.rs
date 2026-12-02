use std::marker::PhantomData;

use crate::protocol::bep15::event::Event;

use super::action::Action;
use super::ip::Ip;
use super::response;
use super::response::Response;
use bytes::{BufMut, BytesMut};

pub struct RequestPacket<'req, A, R> {
    connection_id: u64, // protocol_id for Connect reqs
    transaction_id: u32,
    payload: &'req R,
    _pd: PhantomData<A>,
}

impl<'req, A, R> RequestPacket<'req, A, R> {
    pub fn new(connection_id: u64, transaction_id: u32, payload: &'req R) -> Self {
        Self {
            connection_id,
            transaction_id,
            payload,
            _pd: PhantomData,
        }
    }
}

impl<A, R> Encode for RequestPacket<'_, A, R>
where
    R: Request<A>,
{
    fn encode(&self, bytes: &mut BytesMut) {
        bytes.put_u64(self.connection_id);
        bytes.put_u32(R::ACTION as u32);
        bytes.put_u32(self.transaction_id);

        self.payload.encode(bytes);
    }
}

pub trait Encode {
    fn encode(&self, bytes: &mut BytesMut);
}

pub trait Request<A>: Encode {
    type Response: Response;

    const ACTION: Action;
}

#[derive(Debug)]
pub struct Connect;

impl<A> Request<A> for Connect {
    type Response = response::Connect;
    const ACTION: Action = Action::Connect;
}

impl Encode for Connect {
    fn encode(&self, _bytes: &mut BytesMut) {
        //
    }
}

pub struct Announce {
    pub info_hash: [u8; 20],
    pub peer_id: [u8; 20],
    pub downloaded: u64,
    pub left: u64,
    pub uploaded: u64,
    pub event: Event,
    pub ip_address: u32,
    pub key: u32,
    pub num_want: i32,
    pub port: u16,
}

impl Encode for Announce {
    fn encode(&self, bytes: &mut BytesMut) {
        let Self {
            info_hash,
            peer_id,
            downloaded,
            left,
            uploaded,
            event,
            ip_address,
            key,
            num_want,
            port,
        } = self;
        bytes.put_slice(info_hash);
        bytes.put_slice(peer_id);
        bytes.put_u64(*downloaded);
        bytes.put_u64(*left);
        bytes.put_u64(*uploaded);
        bytes.put_u32(*event as u32);
        bytes.put_u32(*ip_address);
        bytes.put_u32(*key);
        bytes.put_i32(*num_want);
        bytes.put_u16(*port);
    }
}

impl<A> Request<A> for Announce
where
    A: Ip,
{
    type Response = response::Announce<A>;
    const ACTION: Action = Action::Announce;
}

pub struct Scrape {
    pub info_hash: Vec<[u8; 20]>,
}

impl Encode for Scrape {
    fn encode(&self, bytes: &mut BytesMut) {
        let Self { info_hash } = self;

        for ih in info_hash {
            bytes.put_slice(ih);
        }
    }
}

impl<A> Request<A> for Scrape {
    type Response = response::Scrape;
    const ACTION: Action = Action::Scrape;
}
