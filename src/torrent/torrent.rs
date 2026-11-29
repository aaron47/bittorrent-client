use std::time::Duration;
use anyhow::{Context, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use url::Url;
use url::form_urlencoded::byte_serialize;

pub struct TorrentFile {
    pub announce: String,
    pub info_hash: [u8; 20],
    pub pieces_hash: Vec<[u8; 20]>,
    pub pieces_length: usize,
    pub length: usize,
    pub name: String,
}

#[derive(Serialize, Deserialize, Debug)]
struct BencodePeerResponse {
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
            .append_pair("left", &self.length.to_string());

        let query = format!(
            "{}&info_hash={}&peer_id={}",
            url.query().unwrap_or_default(),
            info_hash,
            peer_id
        );

        url.set_query(Some(query.as_str()));

        Ok(url.to_string())
    }
    async fn request_peers(&self, peer_id: &[u8; 20], port: u16) -> Result<BencodePeerResponse> {
        let url = self.build_tracker_url(peer_id, port)?;
        let client = Client::builder().timeout(Duration::from_secs(10)).build()?;

        let body = client.get(url).send().await?.bytes().await?;
        let peer_res: BencodePeerResponse = serde_bencode::from_bytes(body.as_ref())?;

        Ok(peer_res)
    }
}
