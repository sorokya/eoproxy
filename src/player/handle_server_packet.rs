use bytes::Bytes;
use eo::protocol::{PacketAction, PacketFamily};

use crate::player::server::init;

use super::{
    server::{
        attack, gather, item, login, map, npc, npc_range, paperdoll, play, player, players, r#move,
        range, refresh, security,
    },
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

    if action == PacketAction::Result && family == PacketFamily::Play {
        data = play::result(player.clone(), data).await;
    }

    if action == PacketAction::Confirm && family == PacketFamily::Play {
        data = play::confirm(player.clone(), data).await;
    }

    if action == PacketAction::Request && family == PacketFamily::Map {
        data = map::request(player.clone(), data).await;
    }

    if action == PacketAction::Update && family == PacketFamily::Map {
        data = map::update(player.clone(), data).await;
    }

    if action == PacketAction::Confirm && family == PacketFamily::Login {
        data = login::confirm(player.clone(), data).await;
    }

    if action == PacketAction::Result && family == PacketFamily::Refresh {
        data = refresh::result(player.clone(), data).await;
    }

    if action == PacketAction::Result && family == PacketFamily::Paperdoll {
        data = paperdoll::result(player.clone(), data).await;
    }

    if action == PacketAction::Set && family == PacketFamily::Move {
        data = r#move::set(player.clone(), data).await;
    }

    if action == PacketAction::Update && family == PacketFamily::Npc {
        data = npc::update(player.clone(), data).await;
    }

    if action == PacketAction::Set && family == PacketFamily::Npc {
        data = npc::set(player.clone(), data).await;
    }

    if action == PacketAction::Result && family == PacketFamily::Range {
        data = range::result(player.clone(), data).await;
    }

    if action == PacketAction::Result && family == PacketFamily::Move {
        data = r#move::result(player.clone(), data).await;
    }

    if action == PacketAction::Update && family == PacketFamily::Players {
        data = players::update(player.clone(), data).await;
    }

    if action == PacketAction::Delete && family == PacketFamily::Player {
        data = player::delete(player.clone(), data).await;
    }

    if action == PacketAction::Hit && family == PacketFamily::Attack {
        data = attack::hit(player.clone(), data).await;
    }

    if action == PacketAction::Close && family == PacketFamily::Attack {
        data = attack::close(player.clone(), data).await;
    }

    if action == PacketAction::Drop && family == PacketFamily::Attack {
        data = attack::drop(player.clone(), data).await;
    }

    if action == PacketAction::Add && family == PacketFamily::Item {
        data = item::add(player.clone(), data).await;
    }

    if action == PacketAction::Delete && family == PacketFamily::Item {
        data = item::delete(player.clone(), data).await;
    }

    if action == PacketAction::Pickup && family == PacketFamily::Item {
        data = item::pickup(player.clone(), data).await;
    }

    if action == PacketAction::Result && family == PacketFamily::NPCRange {
        data = npc_range::result(player.clone(), data).await;
    }

    if action == PacketAction::Update && family == PacketFamily::Gather {
        data = gather::update(player.clone(), data).await;
    }

    if action == PacketAction::Spawn && family == PacketFamily::Gather {
        data = gather::spawn(player.clone(), data).await;
    }

    let is_ping = (family == PacketFamily::System && action == PacketAction::Syn3)
        || (family == PacketFamily::Security && action == PacketAction::Set);
    let is_sleeping = player.get_sleeping().await;

    if data.len() > 0 && (!is_sleeping || is_ping) {
        player.send_to_client(action, family, data);
    }

    player.set_handling_server_packet(false).await;

    Ok(())
}
