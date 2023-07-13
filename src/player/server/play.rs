use bytes::Bytes;
use eo::data::{EOShort, Serializeable, StreamReader};

use crate::player::PlayerHandle;

pub async fn confirm(player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    let modifier = reader.get_char() as EOShort;

    player.set_server_encryption_modifier(modifier).await;

    data
}
