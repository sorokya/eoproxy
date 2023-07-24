use bytes::Bytes;
use eo::{
    data::{Serializeable, StreamReader},
    protocol::server::r#move::{Result, Set},
};

use crate::{
    player::PlayerHandle,
    ws::{Message, WSItem},
};

pub async fn set(player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    let mut set = Set::default();
    set.deserialize(&reader);

    player.send_message_to_web_sockets(crate::ws::Message::CharacterMove {
        id: set.player_id,
        x: set.coords.x,
        y: set.coords.y,
        direction: set.direction.to_char(),
    });

    data
}

pub async fn result(player: PlayerHandle, data: Bytes) -> Bytes {
    let mut reader = StreamReader::new(data.clone());

    debug!("{:X?}", &data[..]);

    let mut result = Result::default();
    result.deserialize(&mut reader);

    for item in result.items {
        player.send_message_to_web_sockets(Message::AddItem(WSItem {
            index: item.index,
            id: item.id,
            power: item.power,
            accuracy: item.accuracy,
            dexterity: item.dexterity,
            defense: item.defense,
            vitality: item.vitality,
            aura: item.aura,
            amount: item.amount,
            x: item.coords.x,
            y: item.coords.y,
        }));
    }

    data
}
