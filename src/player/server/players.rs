use bytes::Bytes;
use eo::{
    data::{Serializeable, StreamReader},
    protocol::server::players::Update,
};

use crate::{player::PlayerHandle, utils::character_map_info_to_ws, ws::Message};

pub async fn update(player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    let mut update = Update::default();
    update.deserialize(&reader);

    info!("{:?}", update);

    for character in &update.characters {
        player.send_message_to_web_sockets(Message::AddCharacter(character_map_info_to_ws(
            &character,
        )));
    }

    data
}
