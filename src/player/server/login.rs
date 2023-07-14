use bytes::Bytes;
use eo::data::{EOShort, Serializeable, StreamReader};

use crate::player::PlayerHandle;

pub async fn confirm(player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    data
}
