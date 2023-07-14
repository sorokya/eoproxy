use bytes::Bytes;
use eo::{
    data::{EOShort, Serializeable, StreamReader},
    protocol::client::login::Request,
};

use crate::player::PlayerHandle;

pub async fn request(player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    let mut request = Request::default();
    request.deserialize(&reader);

    info!(
        "{{username: \"{}\", password: \"********\"}}",
        request.username
    );

    data
}
