use bytes::Bytes;
use eo::{
    data::{EOInt, Serializeable, StreamReader},
    protocol::server::init::{Init, InitData},
};

use crate::{
    player::{PlayerHandle, PlayerState},
    ws::Message,
};

pub async fn init(player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    let mut result = Init::default();
    result.deserialize(&reader);

    info!("Server init result: {:?}", result);

    if let InitData::Ok(data) = result.data {
        player.set_id(data.player_id).await;
        player.send_message_to_web_sockets(Message::SetPlayerId { id: data.player_id });
        player.set_initial_sequence(data.seq_bytes).await;
        player
            .set_encryption_keys(data.server_encryption_key, data.client_encryption_key)
            .await;
        player.set_state(PlayerState::Initialized);
        player.increment_extra_param(data.unk1 as EOInt).await;
    }

    data
}
