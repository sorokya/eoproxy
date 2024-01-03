use bytes::Bytes;
use eo::{
    data::{Serializeable, StreamReader},
    protocol::server::connection::Player,
};

use crate::player::PlayerHandle;

pub async fn player(player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    let mut packet = Player::default();
    packet.deserialize(&reader);

    player.set_ping_sequence(packet.seq1, packet.seq2).await;

    data
}
