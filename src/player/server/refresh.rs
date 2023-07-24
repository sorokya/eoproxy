use bytes::Bytes;
use eo::{
    data::{Serializeable, StreamBuilder, StreamReader},
    protocol::server::refresh::Result,
};

use crate::{player::PlayerHandle, utils::nearby_to_ws_message};

pub async fn result(player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    let mut result = Result::default();
    result.deserialize(&reader);

    player.send_message_to_web_sockets(nearby_to_ws_message(&result.nearby));

    player.update_nearby_info(result.nearby.clone()).await;

    debug!("{:?}", result);

    let mut builder = StreamBuilder::new();
    result.serialize(&mut builder);

    builder.get()
}
