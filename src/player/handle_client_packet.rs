use std::time::Duration;

use bytes::Bytes;
use eo::{
    data::decode_number,
    protocol::{PacketAction, PacketFamily},
};

use crate::{utils::log_packet, PacketDirection};

use super::{
    client::{cast, spell, talk},
    PlayerHandle,
};

pub async fn handle_client_packet(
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

    let mut data = if action == PacketAction::Init && family == PacketFamily::Init {
        packet.slice(2..)
    } else {
        packet.slice(3..)
    };

    //log_packet(PacketDirection::ClientToServer, &family, &action, &data);

    if action == PacketAction::Tell && family == PacketFamily::Talk {
        data = talk::tell(player.clone(), data).await;
    }

    if action == PacketAction::Request && family == PacketFamily::Spell {
        data = spell::request(player.clone(), data).await;
    }

    if action == PacketAction::TargetSelf && family == PacketFamily::Spell {
        data = cast::target_self(player.clone(), data).await;
    }

    if action == PacketAction::TargetOther && family == PacketFamily::Spell {
        data = cast::target_other(player.clone(), data).await;
    }

    // if action == PacketAction::Init && family == PacketFamily::Init {
    //     data = init::init(player.clone(), data).await;
    // }
    //
    // if action == PacketAction::Request && family == PacketFamily::Play {
    //     data = play::request(player.clone(), data).await;
    // }
    //
    // if action == PacketAction::Private && family == PacketFamily::Chat {
    //     data = chat::private(player.clone(), data).await;
    // }
    //
    // if action == PacketAction::Request && family == PacketFamily::Login {
    //     data = login::request(player.clone(), data).await;
    // }
    //
    // if action == PacketAction::Cast && family == PacketFamily::Move {
    //     data = r#move::cast(player.clone(), data).await;
    // }
    //
    // if action == PacketAction::Set && family == PacketFamily::Move {
    //     data = r#move::set(player.clone(), data).await;
    // }
    //
    // if action == PacketAction::Hit && family == PacketFamily::Move {
    //     data = r#move::hit(player.clone(), data).await;
    // }
    //
    // if action == PacketAction::Open && family == PacketFamily::Global {
    //     data = Bytes::new();
    // }
    //
    // if action == PacketAction::Play && family == PacketFamily::Global {
    //     data = Bytes::new();
    // }

    // let is_ping = (family == PacketFamily::System && action == PacketAction::Syn2)
    //     || (family == PacketFamily::Security && action == PacketAction::Syn1);
    // let is_sleeping = player.get_sleeping().await;

    if data.len() > 0 {
        player.send_to_server(action, family, data);
    }

    player.set_handling_client_packet(false).await;

    Ok(())
}
