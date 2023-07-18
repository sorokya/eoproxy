use bytes::Bytes;
use eo::{
    data::{Serializeable, StreamBuilder, StreamReader},
    protocol::server::refresh::Result,
};

use crate::player::PlayerHandle;

pub async fn result(player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    let mut result = Result::default();
    result.deserialize(&reader);

    player.update_nearby_info(result.nearby.clone()).await;

    let player_id = player.get_id().await;
    if let Some(character) = result
        .nearby
        .characters
        .iter_mut()
        .find(|c| c.id == player_id)
    {
        // character.unk5 = 96;
    }

    debug!("{:?}", result);

    let mut builder = StreamBuilder::new();
    result.serialize(&mut builder);

    builder.get()
}
