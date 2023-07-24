use bytes::Bytes;
use eo::{
    data::{Serializeable, StreamReader},
    protocol::server::item::{Add, Delete, Pickup},
};

use crate::{
    player::PlayerHandle,
    ws::{Message, WSItem},
};

pub async fn add(player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    let mut add = Add::default();
    add.deserialize(&reader);

    player.send_message_to_web_sockets(Message::AddItem(WSItem {
        index: add.index,
        id: add.id,
        power: add.power,
        accuracy: add.accuracy,
        dexterity: add.dexterity,
        defense: add.defense,
        vitality: add.vitality,
        aura: add.aura,
        amount: add.amount,
        x: add.coords.x,
        y: add.coords.y,
    }));

    data
}

pub async fn delete(player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    let mut delete = Delete::default();
    delete.deserialize(&reader);

    player.send_message_to_web_sockets(Message::RemoveItem(delete.index));

    data
}

pub async fn pickup(player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    let mut pickup = Pickup::default();
    pickup.deserialize(&reader);

    player.send_message_to_web_sockets(Message::RemoveItem(pickup.index));

    data
}
