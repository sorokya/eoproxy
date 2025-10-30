use bytes::Bytes;
use chrono::Utc;

use crate::player::PlayerHandle;

pub async fn request(player: PlayerHandle, data: Bytes) -> Bytes {
    let now = Utc::now();
    player.set_timestamp(now);

    data
}
