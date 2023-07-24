use bytes::Bytes;
use eo::protocol::{PacketAction, PacketFamily};

use super::{
    client::{chat, init, login, play, r#move},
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

    if action == PacketAction::Private && family == PacketFamily::Chat {
        data = chat::private(player.clone(), data).await;
    }

    if action == PacketAction::Request && family == PacketFamily::Login {
        data = login::request(player.clone(), data).await;
    }

    if action == PacketAction::Cast && family == PacketFamily::Move {
        data = r#move::cast(player.clone(), data).await;
    }

    if action == PacketAction::Set && family == PacketFamily::Move {
        data = r#move::set(player.clone(), data).await;
    }

    if action == PacketAction::Hit && family == PacketFamily::Move {
        data = r#move::hit(player.clone(), data).await;
    }

    if action == PacketAction::Open && family == PacketFamily::Global {
        data = Bytes::new();
    }

    if action == PacketAction::Close && family == PacketFamily::Global {
        data = Bytes::new();
    }

    let is_ping = (family == PacketFamily::System && action == PacketAction::Syn2)
        || (family == PacketFamily::Security && action == PacketAction::Syn1);
    let is_sleeping = player.get_sleeping().await;

    if data.len() > 0 && (!is_sleeping || is_ping) {
        player.send_to_server(action, family, data);
    }

    player.set_handling_client_packet(false).await;

    Ok(())
}
