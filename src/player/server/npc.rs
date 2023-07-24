use bytes::Bytes;
use eo::{
    data::{Serializeable, StreamReader},
    protocol::server::npc::{Set, Update},
};

use crate::{
    player::PlayerHandle,
    ws::{Message, WSNPC},
};

pub async fn set(player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    debug!("{:X?}", &data[..]);

    let mut set = Set::default();
    set.deserialize(&reader);

    for position_update in set.pos {
        player.send_message_to_web_sockets(Message::NpcMove {
            index: position_update.index,
            x: position_update.coords.x,
            y: position_update.coords.y,
            direction: position_update.direction.to_char(),
        });
    }

    data
}

pub async fn update(player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    let mut update = Update::default();
    update.deserialize(&reader);

    for npc in update.npcs {
        player.send_message_to_web_sockets(Message::AddNpc(WSNPC {
            index: npc.index,
            id: npc.id,
            x: npc.coords.x,
            y: npc.coords.y,
        }));
    }

    data
}
