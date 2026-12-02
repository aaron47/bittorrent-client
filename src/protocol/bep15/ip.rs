use anyhow::{Result, bail};
use bytes::{BufMut, BytesMut};
use std::net::{Ipv4Addr, Ipv6Addr};
use tokio::net::UdpSocket;

trait Sealed {}

#[allow(private_bounds)]
#[allow(async_fn_in_trait)]
pub trait Ip: Sealed {
    async fn bind_socket(port: u16) -> Result<UdpSocket>;
    fn encode(&self, bytes: &mut BytesMut);
    fn from_bytes(bytes: &[u8]) -> Result<Self>
    where
        Self: Sized;
}

impl Sealed for Ipv4Addr {}
impl Ip for Ipv4Addr {
    async fn bind_socket(port: u16) -> Result<UdpSocket> {
        UdpSocket::bind((Self::UNSPECIFIED, port))
            .await
            .map_err(anyhow::Error::from)
    }

    fn encode(&self, bytes: &mut BytesMut) {
        bytes.put_u32(self.to_bits());
    }

    fn from_bytes(bytes: &[u8]) -> Result<Self>
    where
        Self: Sized,
    {
        let Some(bytes) = bytes.as_array::<{ size_of::<Self>() }>() else {
            bail!("This isnt an ipv4.")
        };

        Ok(Self::from_bits(u32::from_be_bytes(*bytes)))
    }
}

impl Sealed for Ipv6Addr {}
impl Ip for Ipv6Addr {
    async fn bind_socket(port: u16) -> Result<UdpSocket> {
        UdpSocket::bind((Self::UNSPECIFIED, port))
            .await
            .map_err(anyhow::Error::from)
    }

    fn encode(&self, bytes: &mut BytesMut) {
        bytes.put_u128(self.to_bits())
    }

    fn from_bytes(bytes: &[u8]) -> Result<Self>
    where
        Self: Sized,
    {
        let Some(bytes) = bytes.as_array::<{ size_of::<Self>() }>() else {
            bail!("This isnt an ipv6!!")
        };

        Ok(Self::from_bits(u128::from_be_bytes(*bytes)))
    }
}
