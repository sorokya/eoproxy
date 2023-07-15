use bytes::Bytes;
use eo::protocol::{PacketAction, PacketFamily};

use crate::player::PlayerHandle;

pub async fn cast(player: PlayerHandle, data: Bytes) -> Bytes {
    player.send_to_server(PacketAction::Set, PacketFamily::Move, data);
    Bytes::new()
}
