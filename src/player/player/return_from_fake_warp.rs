use bytes::Bytes;
use eo::protocol::{Coords, PacketAction, PacketFamily};
use tokio::sync::oneshot;

use super::Player;
impl Player {
    pub async fn return_from_fake_warp(&mut self, respond_to: oneshot::Sender<()>) {
        let (tx, rx) = oneshot::channel();
        self.fake_warp(
            self.last_warp.as_ref().unwrap().map_id,
            Coords::default(),
            tx,
        )
        .await;
        let _ = rx.await;
        self.sleeping = false;
        self.send_to_server(
            PacketAction::Request,
            PacketFamily::Refresh,
            Bytes::from(vec![0xFF]),
        )
        .await;

        let _ = respond_to.send(());
    }
}
