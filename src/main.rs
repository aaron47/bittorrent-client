use anyhow::{Context, Result, bail};
use bittorrent_client::{protocol::bep15::client::Client, torrent::open};
use log::debug;
use std::{fs::File, net::Ipv4Addr};
use url::Url;

#[tokio::main]
async fn main() -> Result<()> {
    pretty_env_logger::init();
    let mut file = File::open("./torrents/big-buck-bunny.torrent").context("failed to open torrent")?;

    let torrent = open(&mut file).context("failed to open torrent")?;

    println!("Tracker: {}", torrent.announce);
    println!("File name: {}", torrent.info.name);
    println!("Piece length: {} bytes", torrent.info.piece_length);
    println!("Number of pieces: {}", torrent.info.pieces.len() / 20);

    // let peer_id: [u8; 20] = rand::random();
    // let port: u16 = 6666;
    // let peers = torrent
    //     .into_torrent_file()?
    //     .request_peers(&peer_id, port)
    //     .await?;
    // println!("PEERS: {peers:?}");
    //

    let mut selected_client = None;

    for announce in torrent.announce_list.iter().flatten() {
        let url = Url::parse(announce)?;

        if url.scheme() != "udp" {
            continue;
        }

        let (Some(host), Some(port)) = (url.host_str(), url.port()) else {
            bail!(":(");
        };

        debug!("tracker: {host}:{port}");
        if let Ok(client) = Client::<Ipv4Addr>::connect((host, port)).await {
            selected_client = Some(client);
            break;
        };
    }

    let Some(client) = selected_client else {
        bail!("no tracker has been selected");
    };

    println!("selected client: {client:?}");

    Ok(())
}
