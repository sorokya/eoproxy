use bytes::Bytes;
use eo::protocol::{PacketAction, PacketFamily};

use crate::{player::server::init, utils::log_packet, PacketDirection};

use super::{
    server::{connection, effect, walk, warp},
    PlayerHandle,
};

pub async fn handle_server_packet(
    packet: Bytes,
    player: PlayerHandle,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let action = match PacketAction::from_byte(packet[0]) {
        Some(action) => action,
        None => {
            error!(
                "Invalid packet action! This should never happen..\nPacket: {:?}",
                &packet[..]
            );
            return Ok(());
        }
    };

    let family = match PacketFamily::from_byte(packet[1]) {
        Some(family) => family,
        None => {
            error!(
                "Invalid packet family! This should never happen..\nPacket: {:?}",
                &packet[..]
            );
            return Ok(());
        }
    };

    let mut data = packet.slice(2..);

    log_packet(PacketDirection::ServerToClient, &family, &action, &data);

    if action == PacketAction::Init && family == PacketFamily::Init {
        data = init::init(player.clone(), data).await;
    }

    if action == PacketAction::Player && family == PacketFamily::Connection {
        data = connection::player(player.clone(), data).await;
    }

    if action == PacketAction::Use && family == PacketFamily::Effect {
        data = effect::r#use(player.clone(), data).await;
    }

    if action == PacketAction::Report && family == PacketFamily::Effect {
        data = effect::report(player.clone(), data).await;
    }

    if action == PacketAction::Spec && family == PacketFamily::Effect {
        data = effect::spec(player.clone(), data).await;
    }

    if action == PacketAction::TargetOther && family == PacketFamily::Effect {
        data = effect::spec(player.clone(), data).await;
    }

    if action == PacketAction::Reply && family == PacketFamily::Walk {
        data = walk::reply(player.clone(), data).await;
    }

    if action == PacketAction::Request && family == PacketFamily::Warp {
        data = warp::request(player.clone(), data).await;
    }

    // if data.len() > 0 {
    player.send_to_client(action, family, data);
    // }

    player.set_handling_server_packet(false).await;

    Ok(())
}
