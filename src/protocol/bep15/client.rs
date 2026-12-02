use std::{marker::PhantomData, time::Duration};

use anyhow::{Result, anyhow, bail};
use bytes::{Buf, BytesMut};
use log::{debug, error};
use tokio::net::{ToSocketAddrs, UdpSocket};

use super::{
    action::Action,
    request::{Connect, Encode, Request, RequestPacket},
    response::{self, Decode, ResponsePacket},
};

use super::ip::Ip;

#[derive(Debug)]
pub struct Client<A> {
    socket: UdpSocket,
    recv_buf: BytesMut,
    connection_id: u64,
    _pd: PhantomData<A>,
}

impl<A> Client<A> {
    const MAX_RECV_BUFFER_SIZE: usize = 65_535;
    const PROTOCOL_ID: u64 = 0x41727101980;

    fn check_transaction_id(expected: u32, received: u32) -> Result<()> {
        (expected.eq(&received)).ok_or(anyhow!("mismatched transaction id"))
    }

    pub async fn connect(addr: impl ToSocketAddrs) -> Result<Self>
    where
        A: Ip,
    {
        let socket: UdpSocket = A::bind_socket(0).await?;
        debug!("Socket: {socket:?}");
        socket.connect(addr).await?;

        let mut client = Self {
            socket,
            recv_buf: BytesMut::with_capacity(Self::MAX_RECV_BUFFER_SIZE),
            connection_id: Self::PROTOCOL_ID,
            _pd: PhantomData,
        };

        debug!("waiting for response from socket");

        let response = client.request(&Connect).await?;

        debug!("socket response: {response:?}");

        client.connection_id = response.connection_id;

        Ok(client)
    }

    async fn do_transfer<'recv>(&'recv mut self, send_buf: &[u8]) -> Result<&'recv [u8]> {
        // send the packet over udp
        self.socket.send(&send_buf).await?;

        // clear the buffer from any previous responses and receive new response
        self.recv_buf.clear();
        self.socket.recv_buf(&mut self.recv_buf).await?;

        // get the underlying slice from our recv buffer
        Ok(self.recv_buf.as_ref())
    }

    pub async fn request<R>(&mut self, request: &R) -> Result<R::Response>
    where
        R: Request<A>,
    {
        // generate random transaction id
        let transaction_id: u32 = rand::random();

        // wrap the request in the wrapper packet struct with the shared fields (connection_id, transaction_id)
        let req = RequestPacket::new(self.connection_id, transaction_id, request);

        // encode the request packet
        let mut send_buf = BytesMut::new();
        req.encode(&mut send_buf);

        debug!("sent buffer: {send_buf:02X?}");

        const TIMEOUT: Duration = Duration::from_secs(5);
        const MAX_RETRIES: u8 = 3;
        let mut retries = 0;

        let mut recv_buf = loop {
            if retries == MAX_RETRIES {
                bail!("max retries reached...");
            }

            retries += 1;

            match tokio::time::timeout(TIMEOUT, self.do_transfer(&send_buf)).await {
                Ok(Ok(recv_buf)) => break recv_buf,
                Ok(Err(error)) => bail!(error),
                Err(..) => error!("Failed to connect to tracker"),
            }
        };

        // check which action it responded with
        let action = recv_buf.try_get_u32()?;
        let action: Action = action.try_into()?;

        let response_packet = if action == R::ACTION {
            ResponsePacket::from_bytes(&mut recv_buf)?
        } else if action == Action::Error {
            let error = ResponsePacket::<response::Error>::from_bytes(&mut recv_buf)?;

            Self::check_transaction_id(transaction_id, error.transaction_id)?;

            bail!("BEP 15 ERROR: {}", error.payload.message);
        } else {
            bail!("unexpected '{action:?}' response to request '{:?}'", R::ACTION);
        };

        // ensure the server responded with the same transaction id we created
        Self::check_transaction_id(transaction_id, response_packet.transaction_id)?;

        debug!("recv buf len :{}", recv_buf.len());
        
        // ensure no left over bytes from the udp packet
        if !recv_buf.is_empty() {
            bail!("leftover bytes from udp datagram");
        }

        Ok(response_packet.payload)
    }
}
