use bytes::Bytes;
use eo::{
    data::{Serializeable, StreamReader},
    protocol::{
        client::r#move::{Cast, Hit, Set},
        PacketAction, PacketFamily,
    },
};

use crate::{player::PlayerHandle, ws::Message};

pub async fn cast(player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    let mut cast = Cast::default();
    cast.deserialize(&reader);

    let id = player.get_id().await;
    player.send_message_to_web_sockets(Message::CharacterMove {
        id,
        x: cast.coords.x,
        y: cast.coords.y,
        direction: cast.direction.to_char(),
    });

    player.send_to_server(PacketAction::Set, PacketFamily::Move, data);
    Bytes::new()
}

pub async fn set(player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    let mut set = Set::default();
    set.deserialize(&reader);

    let id = player.get_id().await;
    player.send_message_to_web_sockets(Message::CharacterMove {
        id,
        x: set.coords.x,
        y: set.coords.y,
        direction: set.direction.to_char(),
    });

    data
}

pub async fn hit(player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    let mut hit = Hit::default();
    hit.deserialize(&reader);

    let id = player.get_id().await;
    player.send_message_to_web_sockets(Message::CharacterMove {
        id,
        x: hit.coords.x,
        y: hit.coords.y,
        direction: hit.direction.to_char(),
    });

    data
}
