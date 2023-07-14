use bytes::Bytes;
use eo::protocol::{PacketAction, PacketFamily};

use crate::player::server::init;

use super::{
    server::{login, map, play, security},
    PlayerHandle,
};

pub async fn handle_server_packet(
    packet: Bytes,
    player: PlayerHandle,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let action = PacketAction::from_byte(packet[0]).unwrap();
    let family = PacketFamily::from_byte(packet[1]).unwrap();
    let mut data = packet.slice(2..);

    if action == PacketAction::Init && family == PacketFamily::Init {
        data = init::init(player.clone(), data).await;
    }

    if action == PacketAction::Set && family == PacketFamily::Security {
        data = security::set(player.clone(), data).await;
    }

    if action == PacketAction::Confirm && family == PacketFamily::Play {
        data = play::confirm(player.clone(), data).await;
    }

    if action == PacketAction::Request && family == PacketFamily::Map {
        data = map::request(player.clone(), data).await;
    }

    if action == PacketAction::Confirm && family == PacketFamily::Login {
        data = login::confirm(player.clone(), data).await;
    }

    if data.len() > 0 {
        player.send_to_client(action, family, data);
    }

    player.set_handling_server_packet(false).await;

    Ok(())
}
