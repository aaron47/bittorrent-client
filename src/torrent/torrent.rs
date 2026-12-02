use crate::torrent::bencode_torrent::TorrentFileField;
use anyhow::{Context, Result, bail};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use url::Url;
use url::form_urlencoded::byte_serialize;

pub enum TorrentData {
    SingleFile { length: usize },
    MultipleFiles(Vec<TorrentFileField>),
}

pub struct TorrentFile {
    pub announce: String,
    pub announce_list: Vec<String>,
    pub info_hash: [u8; 20],
    pub pieces_hash: Vec<[u8; 20]>,
    pub pieces_length: usize,
    // pub length: usize,
    pub name: String,
    pub data: TorrentData,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct BencodePeerResponse {
    interval: usize,
    peers: String,
}

impl TorrentFile {
    fn build_tracker_url(&self, peer_id: &[u8; 20], port: u16) -> Result<String> {
        let mut url = Url::parse(&self.announce).context("Failed to parse url")?;
        let info_hash: String = byte_serialize(&self.info_hash).collect();
        let peer_id: String = byte_serialize(peer_id).collect();

        url.query_pairs_mut()
            .append_pair("port", &port.to_string())
            .append_pair("uploaded", "0")
            .append_pair("downloaded", "0")
            .append_pair("compact", "1")
            .append_pair(
                "left",
                &match &self.data {
                    TorrentData::SingleFile { length } => length.to_string(),
                    TorrentData::MultipleFiles(files) => files
                        .iter()
                        .fold(0, |curr, next| curr + next.length)
                        .to_string(),
                },
            );

        let query = format!("{}&info_hash={}&peer_id={}", url.query().unwrap_or_default(), info_hash, peer_id);

        url.set_query(Some(query.as_str()));

        Ok(url.to_string())
    }
    pub async fn request_peers(&self, peer_id: &[u8; 20], port: u16) -> Result<BencodePeerResponse> {
        let url = self.build_tracker_url(peer_id, port)?;
        let client = Client::builder().timeout(Duration::from_secs(60)).build()?;

        let body = client.get(url).send().await?.bytes().await?;
        let peer_res: BencodePeerResponse = serde_bencode::from_bytes(body.as_ref())?;

        Ok(peer_res)
    }

    pub async fn request_peers2(&self, peer_id: &[u8; 20], port: u16) -> Result<BencodePeerResponse> {
        let url = Url::parse(&self.announce)?;
        match url.scheme() {
            "http" => {
                let url = self.build_tracker_url(peer_id, port)?;
                let client = Client::builder().timeout(Duration::from_secs(60)).build()?;

                let body = client.get(url).send().await?.bytes().await?;
                let peer_res: BencodePeerResponse = serde_bencode::from_bytes(body.as_ref())?;

                Ok(peer_res)
            }
            "udp" => {
                todo!()
            }
            _ => bail!(":D"),
        }
    }
}
