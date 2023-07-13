use bytes::Bytes;
use eo::data::{EOShort, Serializeable, StreamReader};

use crate::player::PlayerHandle;

pub async fn request(player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    reader.get_int(); // player id

    player.set_client_encryption_modifier(reader.get_char() as EOShort);

    data
}
