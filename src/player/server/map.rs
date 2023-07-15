use bytes::Bytes;
use eo::{
    data::{Serializeable, StreamReader},
    protocol::server::map::{Request, Update},
};

use crate::player::PlayerHandle;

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

pub async fn update(_player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    let mut update = Update::default();
    update.deserialize(&reader);

    debug!("{:?}", update);

    data
}
