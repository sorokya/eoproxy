use bytes::Bytes;
use eo::{
    data::{Serializeable, StreamReader},
    protocol::server::npcrange::Result,
};

use crate::{
    player::PlayerHandle,
    ws::{Message, WSNPC},
};

pub async fn result(player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    let mut result = Result::default();
    result.deserialize(&reader);

    for npc in &result.npcs {
        player.send_message_to_web_sockets(Message::AddNpc(WSNPC {
            index: npc.index,
            id: npc.id,
            x: npc.coords.x,
            y: npc.coords.y,
        }));
    }

    data
}
