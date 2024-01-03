use bytes::Bytes;
use chrono::Utc;

use crate::player::PlayerHandle;

pub async fn reply(player: PlayerHandle, data: Bytes) -> Bytes {
    return data;
    let now = Utc::now();
    let previous_timestamp = player.get_timestamp().await;

    if let Some(previous_timestamp) = previous_timestamp {
        info!(
            "Walk latency: {}ms",
            (now - previous_timestamp).num_milliseconds()
        );
    }

    player.set_timestamp(now);

    data
}
