use bytes::Bytes;
use eo::{
    data::{Serializeable, StreamReader},
    protocol::server::range::Result,
};

use crate::{
    player::PlayerHandle,
    utils::character_map_info_to_ws,
    ws::{Message, WSNPC},
};

pub async fn result(player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    let mut result = Result::default();
    result.deserialize(&reader);

    info!("{:?}", result);

    for character in result.characters {
        player.send_message_to_web_sockets(Message::AddCharacter(character_map_info_to_ws(
            &character,
        )));
    }

    for npc in result.npcs {
        player.send_message_to_web_sockets(Message::AddNpc(WSNPC {
            index: npc.index,
            id: npc.id,
            x: npc.coords.x,
            y: npc.coords.y,
        }));
    }

    data
}
