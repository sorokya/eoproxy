use bytes::Bytes;
use chrono::Utc;

use crate::player::PlayerHandle;

pub async fn target_self(player: PlayerHandle, data: Bytes) -> Bytes {
    let now = Utc::now();
    let previous_timestamp = player.get_timestamp().await;

    if let Some(previous_timestamp) = previous_timestamp {
        info!(
            "Cast latency: {}ms",
            (now - previous_timestamp).num_milliseconds()
        );
    }

    data
}

pub async fn target_other(player: PlayerHandle, data: Bytes) -> Bytes {
    let now = Utc::now();
    let previous_timestamp = player.get_timestamp().await;

    if let Some(previous_timestamp) = previous_timestamp {
        info!(
            "Cast latency: {}ms",
            (now - previous_timestamp).num_milliseconds()
        );
    }

    data
}
