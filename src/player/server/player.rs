use bytes::Bytes;
use eo::{
    data::{Serializeable, StreamReader},
    protocol::server::player::Delete,
};

use crate::{player::PlayerHandle, ws::Message};

pub async fn delete(player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    let mut delete = Delete::default();
    delete.deserialize(&reader);

    info!("{:?}", delete);

    player.send_message_to_web_sockets(Message::RemoveCharacter(delete.player_id));

    data
}
