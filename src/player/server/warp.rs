use bytes::Bytes;

use crate::player::PlayerHandle;

pub async fn request(player: PlayerHandle, data: Bytes) -> Bytes {
    let anti_warp = player.get_anti_warp().await;

    if anti_warp {
        return Bytes::new();
    }

    data
}
