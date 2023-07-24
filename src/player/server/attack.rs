use bytes::Bytes;
use eo::{
    data::{EOChar, Serializeable, StreamReader},
    protocol::server::attack::{Close, Drop, Hit},
};

use crate::{
    player::PlayerHandle,
    ws::{Message, WSItem},
};

pub async fn hit(player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    let mut hit = Hit::default();
    hit.deserialize(&reader);

    player.send_message_to_web_sockets(Message::NpcTakeHit {
        index: hit.npc_index as EOChar,
        percent: hit.health_percent,
        damage: hit.damage,
    });

    data
}

pub async fn close(player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    let mut close = Close::default();
    close.deserialize(&reader);

    player.send_message_to_web_sockets(Message::NpcDie(close.npc_index as EOChar));

    data
}

pub async fn drop(player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    let mut drop = Drop::default();
    drop.deserialize(&reader);

    player.send_message_to_web_sockets(Message::NpcDie(drop.npc_index as EOChar));
    player.send_message_to_web_sockets(Message::AddItem(WSItem {
        index: drop.drop_index,
        id: drop.item.id,
        power: drop.item.power,
        accuracy: drop.item.accuracy,
        dexterity: drop.item.dexterity,
        defense: drop.item.defense,
        vitality: drop.item.vitality,
        aura: drop.item.aura,
        amount: drop.item.amount,
        x: drop.coords.x,
        y: drop.coords.y,
    }));

    data
}
