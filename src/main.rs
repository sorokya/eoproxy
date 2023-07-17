const VERSION: &str = "1.0";

#[macro_use]
extern crate log;

#[macro_use]
extern crate serde_derive;

use bytes::Bytes;
use eo::protocol::{PacketAction, PacketFamily};

use lazy_static::lazy_static;

mod character;
mod player;
mod settings;
mod world;
use settings::Settings;
use tokio::{net::TcpListener, signal};
mod bus;
mod utils;

use crate::{player::PlayerHandle, world::WorldHandle};

lazy_static! {
    static ref SETTINGS: Settings = Settings::new().expect("Failed to load settings!");
}

#[derive(Debug)]
pub struct PacketLogEntry {
    pub action: PacketAction,
    pub family: PacketFamily,
    pub data: Bytes,
    pub timestamp: chrono::DateTime<chrono::Local>,
    pub direction: PacketDirection,
}

#[derive(Debug)]
pub enum PacketDirection {
    ClientToServer,
    ServerToClient,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(feature = "console")]
    console_subscriber::init();

    if std::env::var("RUST_LOG").is_err() {
        std::env::set_var("RUST_LOG", "info");
    }

    pretty_env_logger::init();
    println!(
        "'||''''|   ..|''||   '||''|.
||  .    .|'    ||   ||   || ... ..    ...   ... ... .... ...
||''|    ||      ||  ||...|'  ||' '' .|  '|.  '|..'   '|.  |
||       '|.     ||  ||       ||     ||   ||   .|.     '|.|
.||.....|  ''|...|'  .||.     .||.     '|..|' .|  ||.    '|
                                                       .. |
                                                        ''      \nThe rusty endless online proxy: v{}\n",
            VERSION
        );

    let tcp_listener =
        TcpListener::bind(format!("{}:{}", SETTINGS.proxy.host, SETTINGS.proxy.port))
            .await
            .unwrap();

    info!(
        "listening at {}:{}",
        SETTINGS.proxy.host, SETTINGS.proxy.port
    );

    let mut world = WorldHandle::new();

    tokio::spawn(async move {
        loop {
            let (socket, addr) = tcp_listener.accept().await.unwrap();

            let player_id = world.get_random_player_id().await;

            info!("connection accepted ({})", addr);

            let player = match PlayerHandle::new(player_id, socket, world.clone()).await {
                Ok(player) => player,
                Err(e) => {
                    error!("Failed to start player handle: {}", e);
                    continue;
                }
            };

            world.add_player(player_id, player).await;
        }
    });

    match signal::ctrl_c().await {
        Ok(()) => {}

        Err(err) => {
            eprintln!("Unable to listen for shutdown signal: {}", err);
        }
    }

    Ok(())
}
