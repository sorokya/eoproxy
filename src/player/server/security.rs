use bytes::Bytes;
use eo::{
    data::{Serializeable, StreamReader},
    protocol::server::security::Set,
};

use crate::player::PlayerHandle;

pub async fn set(player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    let mut set = Set::default();
    set.deserialize(&reader);

    debug!("Server security set: {:?}", set);

    player.set_ping_sequence(set.seq1, set.seq2).await;

    data
}
