use bytes::Bytes;
use eo::{
    data::{EOByte, EOChar, EOShort, EOThree},
    protocol::{PacketAction, PacketFamily},
};
use tokio::{
    net::TcpStream,
    sync::{mpsc, oneshot},
};

use crate::world::WorldHandle;

use super::{handle_client_packet, handle_server_packet, Command, Player, PlayerState};

#[derive(Debug, Clone)]
pub struct PlayerHandle {
    tx: mpsc::UnboundedSender<Command>,
}

impl PlayerHandle {
    pub async fn new(
        id: EOShort,
        socket: TcpStream,
        world: WorldHandle,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let (tx, rx) = mpsc::unbounded_channel();

        let player = Player::new(id, socket, rx, world).await?;

        let _ = tokio::spawn(run_player(player, PlayerHandle::for_tx(tx.clone())));

        Ok(Self { tx })
    }

    pub fn close(&self, reason: String) {
        let _ = self.tx.send(Command::Close(reason));
    }

    pub fn send_to_client(&self, action: PacketAction, family: PacketFamily, buf: Bytes) {
        let _ = self.tx.send(Command::SendToClient(action, family, buf));
    }

    pub fn send_to_server(&self, action: PacketAction, family: PacketFamily, buf: Bytes) {
        let _ = self.tx.send(Command::SendToServer(action, family, buf));
    }

    pub fn set_busy(&self, busy: bool) {
        let _ = self.tx.send(Command::SetBusy(busy));
    }

    fn for_tx(tx: mpsc::UnboundedSender<Command>) -> Self {
        Self { tx }
    }

    pub fn set_id(&self, player_id: EOShort) {
        let _ = self.tx.send(Command::SetId(player_id));
    }

    pub fn set_initial_sequence(&self, seq_bytes: [EOByte; 2]) {
        let _ = self.tx.send(Command::SetInitialSequence {
            s1: seq_bytes[0],
            s2: seq_bytes[1],
        });
    }

    pub fn set_encryption_keys(
        &self,
        server_encryption_key: EOShort,
        client_encryption_key: EOShort,
    ) {
        let _ = self.tx.send(Command::SetEncryptionKeys {
            server_encryption_key,
            client_encryption_key,
        });
    }

    pub fn remember_challenge(&self, challenge: EOThree) {
        let _ = self.tx.send(Command::RememberChallenge(challenge));
    }

    pub fn set_state(&self, state: PlayerState) {
        let _ = self.tx.send(Command::SetState(state));
    }

    pub async fn set_ping_sequence(&self, s1: EOShort, s2: EOChar) {
        let (tx, rx) = oneshot::channel();
        let _ = self.tx.send(Command::SetPingSequence {
            respond_to: tx,
            s1,
            s2,
        });
        rx.await.unwrap();
    }

    pub fn set_client_encryption_modifier(&self, value: EOShort) {
        let _ = self.tx.send(Command::SetClientEncryptionModifier(value));
    }

    pub fn set_server_encryption_modifier(&self, value: EOShort) {
        let _ = self.tx.send(Command::SetServerEncryptionModifier(value));
    }
}

async fn run_player(mut player: Player, player_handle: PlayerHandle) {
    loop {
        tokio::select! {
            result = player.client_bus.recv() => match result {
                Some(Ok(packet)) => {
                    player.client_queue.get_mut().push_back(packet);
                },
                Some(Err(e)) => {
                  match e.kind() {
                      std::io::ErrorKind::BrokenPipe => {
                          player_handle.close("Closed by peer".to_string());
                      },
                      _ => {
                          player_handle.close(format!("Due to unknown error: {:?}", e));
                      }
                  }
              },
              None => {
              }
            },
            result = player.server_bus.recv() => match result {
                Some(Ok(packet)) => {
                    player.server_queue.get_mut().push_back(packet);
                },
                Some(Err(e)) => {
                  match e.kind() {
                      std::io::ErrorKind::BrokenPipe => {
                          player_handle.close("Closed by peer".to_string());
                      },
                      _ => {
                          player_handle.close(format!("Due to unknown error: {:?}", e));
                      }
                  }
              },
              None => {
              }
            },
            Some(command) = player.rx.recv() => {
              // TODO: really don't like how this reads.. maybe a better way to do this?
              if !player.handle_command(command).await {
                  break;
              }
          }
        }

        if player.busy {
            continue;
        }

        if let Some(packet) = player.client_queue.get_mut().pop_front() {
            player.busy = true;
            let _ = tokio::task::Builder::new()
                .name("handle_client_packet")
                .spawn(handle_client_packet(packet, player_handle.clone()));
        }

        if let Some(packet) = player.server_queue.get_mut().pop_front() {
            player.busy = true;
            let _ = tokio::task::Builder::new()
                .name("handle_server_packet")
                .spawn(handle_server_packet(packet, player_handle.clone()));
        }

        if let Some(modifier) = player.client_encryption_modifier {
            player
                .client_bus
                .packet_processor
                .update_encryption_from_client(modifier);
            player
                .server_bus
                .packet_processor
                .update_encryption_from_client(modifier);
            player.client_encryption_modifier = None;
        }

        if let Some(modifier) = player.server_encryption_modifier {
            player
                .client_bus
                .packet_processor
                .update_encryption_from_server(modifier);
            player
                .server_bus
                .packet_processor
                .update_encryption_from_server(modifier);
            player.server_encryption_modifier = None;
        }
    }
}
