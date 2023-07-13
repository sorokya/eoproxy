use bytes::Bytes;
use eo::{
    data::decode_number,
    protocol::{PacketAction, PacketFamily},
};

use super::{
    client::{init, play},
    PlayerHandle,
};

pub async fn handle_client_packet(
    packet: Bytes,
    player: PlayerHandle,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let action = PacketAction::from_byte(packet[0]).unwrap();
    let family = PacketFamily::from_byte(packet[1]).unwrap();

    let mut data = if action == PacketAction::Init && family == PacketFamily::Init {
        packet.slice(2..)
    } else {
        packet.slice(3..)
    };

    if action == PacketAction::Init && family == PacketFamily::Init {
        data = init::init(player.clone(), data).await;
    }

    if action == PacketAction::Request && family == PacketFamily::Play {
        data = play::request(player.clone(), data).await;
    }

    if data.len() > 0 {
        player.send_to_server(action, family, data).await;
    }

    player.set_handling_client_packet(false).await;

    Ok(())
}
