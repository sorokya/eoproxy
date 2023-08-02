use bytes::Bytes;
use eo::{
    data::{EOChar, EOShort},
    protocol::{PacketAction, PacketFamily},
};
use tokio::sync::{
    mpsc::{unbounded_channel, UnboundedSender},
    oneshot,
};

use crate::{player::PlayerHandle, ws::WSHandle};

use super::{Command, World};

#[derive(Debug, Clone)]
pub struct WorldHandle {
    tx: UnboundedSender<Command>,
}

impl WorldHandle {
    pub fn new() -> Self {
        let (tx, rx) = unbounded_channel();
        let world = World::new(rx);
        tokio::spawn(run_world(world));

        Self { tx }
    }

    pub async fn add_player(&mut self, player_id: EOShort, player: PlayerHandle) {
        let (tx, rx) = oneshot::channel();
        let _ = self.tx.send(Command::AddPlayer {
            respond_to: tx,
            player_id,
            player,
        });
        rx.await.unwrap();
    }

    pub async fn drop_player(&mut self, player_id: EOShort) {
        let (tx, rx) = oneshot::channel();
        let _ = self.tx.send(Command::DropPlayer {
            respond_to: tx,
            player_id,
        });
        rx.await.unwrap();
    }

    pub async fn get_random_player_id(&self) -> EOShort {
        let (tx, rx) = oneshot::channel();
        let _ = self.tx.send(Command::GetRandomPlayerId { respond_to: tx });
        rx.await.unwrap()
    }

    pub async fn update_player_id(&mut self, old_id: EOShort, new_id: EOShort) {
        let (tx, rx) = oneshot::channel();
        let _ = self.tx.send(Command::UpdatePlayerId {
            respond_to: tx,
            old_id,
            new_id,
        });
        rx.await.unwrap();
    }

    pub async fn add_websocket(&mut self, ws: WSHandle) {
        let (tx, rx) = oneshot::channel();
        let _ = self.tx.send(Command::AddWebSocket { respond_to: tx, ws });
        rx.await.unwrap();
    }

    pub fn send_packet(
        &self,
        player_id: EOShort,
        family: PacketFamily,
        action: PacketAction,
        data: Bytes,
        direction: EOChar,
    ) {
        let _ = self.tx.send(Command::SendPacket {
            player_id,
            family,
            action,
            direction,
            data,
        });
    }
}

async fn run_world(mut world: World) {
    loop {
        if let Some(command) = world.rx.recv().await {
            world.handle_command(command).await;
        }
    }
}
