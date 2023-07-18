use bytes::Bytes;
use eo::{
    data::{EOInt, EOShort, Serializeable, StreamBuilder, StreamReader},
    protocol::server::paperdoll::Result,
};

use crate::player::PlayerHandle;

pub async fn result(_player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    let mut result = Result::default();
    result.deserialize(&reader);

    debug!("{:?}", result);

    result.paperdoll.accessory.id = 1186;
    result.paperdoll.torch.id = 553;

    let mut builder = StreamBuilder::new();
    result.serialize(&mut builder);
    builder.get()
}
