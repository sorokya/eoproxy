use bytes::Bytes;
use eo::{
    data::{Serializeable, StreamReader},
    protocol::server::gather::{Spawn, Update},
};

use crate::{player::PlayerHandle, ws::Message};

pub async fn update(player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    let mut update = Update::default();
    update.deserialize(&reader);

    player.send_message_to_web_sockets(Message::UpdateGatheringAmount {
        index: update.index,
        amount: update.amount,
    });

    data
}

pub async fn spawn(player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    let mut spawn = Spawn::default();
    spawn.deserialize(&reader);

    for resource in spawn.resources {
        player.send_message_to_web_sockets(Message::UpdateGatheringAmount {
            index: resource.index,
            amount: resource.amount,
        })
    }

    data
}
