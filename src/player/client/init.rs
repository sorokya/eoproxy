use bytes::Bytes;
use eo::{
    data::{Serializeable, StreamReader},
    protocol::client::init::Init,
};

use crate::player::PlayerHandle;

pub async fn init(player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    let mut request = Init::default();
    request.deserialize(&reader);

    info!("Client init request: {:?}", request);

    player.remember_challenge(request.challenge).await;

    data
}
