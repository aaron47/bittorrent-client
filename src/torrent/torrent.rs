use url::Url;

pub struct TorrentFile {
    pub announce: String,
    pub info_hash: [u8; 20],
    pub pieces_hash: Vec<[u8; 20]>,
    pub pieces_length: usize,
    pub length: usize,
    pub name: String,
}

impl TorrentFile {
    fn build_tracker_url(&self) -> String {
        let url = Url::parse(&self.announce)?;
    }
}