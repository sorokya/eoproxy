use bytes::Bytes;
use eo::{
    data::{Serializeable, StreamReader},
    protocol::server::map::{Request, Update},
};

use crate::{player::PlayerHandle, utils::nearby_to_ws_message, ws::Message};

pub async fn request(player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    let mut request = Request::default();
    request.deserialize(&reader);

    info!("{:?}", request);

    player
        .set_last_warp(request.map_id, request.session_id)
        .await;

    let anti_warp = player.get_anti_warp().await;
    if anti_warp {
        return Bytes::new();
    }

    data
}

pub async fn update(player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    let mut update = Update::default();
    update.deserialize(&reader);

    debug!("{:?}", update);

    player.send_message_to_web_sockets(Message::SetMapId { id: update.map_id });
    player.send_message_to_web_sockets(nearby_to_ws_message(&update.nearby));

    data
}
