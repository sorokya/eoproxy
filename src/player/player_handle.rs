use bytes::Bytes;
use eo::{
    data::{EOByte, EOChar, EOInt, EOShort, EOThree},
    protocol::{Coords, NearbyInfo, PacketAction, PacketFamily},
};
use tokio::{
    net::TcpStream,
    sync::{mpsc, oneshot},
};

use crate::{
    character::Character,
    world::WorldHandle,
    ws::{Message, WSHandle},
};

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

    pub fn request_map(&self, id: EOShort) {
      let _ = self.tx.send(Command::RequestMap(id));
    }

    pub async fn add_web_socket(&self, ws: WSHandle) {
        let (tx, rx) = oneshot::channel();
        let _ = self.tx.send(Command::AddWebSocket { respond_to: tx, ws });
        rx.await.unwrap();
    }

    pub fn send_message_to_web_sockets(&self, message: Message) {
        let _ = self.tx.send(Command::SendMessageToWebSockets { message });
    }

    pub fn close(&self, reason: String) {
        let _ = self.tx.send(Command::Close(reason));
    }

    pub async fn increment_extra_param(&self, amount: EOInt) {
        let (tx, rx) = oneshot::channel();
        let _ = self.tx.send(Command::IncrementExtraParam {
            respond_to: tx,
            amount,
        });
        rx.await.unwrap();
    }

    pub fn send_to_client(&self, action: PacketAction, family: PacketFamily, buf: Bytes) {
        let _ = self.tx.send(Command::SendToClient(action, family, buf));
    }

    pub fn send_to_server(&self, action: PacketAction, family: PacketFamily, buf: Bytes) {
        let _ = self.tx.send(Command::SendToServer(action, family, buf));
    }

    pub async fn set_handling_client_packet(&self, handling_client_packet: bool) {
        let (tx, rx) = oneshot::channel();
        let _ = self.tx.send(Command::SetHandlingClientPacket {
            respond_to: tx,
            handling_client_packet,
        });
        rx.await.unwrap();
    }

    pub async fn set_handling_server_packet(&self, handling_server_packet: bool) {
        let (tx, rx) = oneshot::channel();
        let _ = self.tx.send(Command::SetHandlingServerPacket {
            respond_to: tx,
            handling_server_packet,
        });
        rx.await.unwrap();
    }

    pub async fn get_anti_warp(&self) -> bool {
        let (tx, rx) = oneshot::channel();
        let _ = self.tx.send(Command::GetAntiWarp { respond_to: tx });
        rx.await.unwrap()
    }

    pub async fn toggle_anti_warp(&self) -> String {
        let (tx, rx) = oneshot::channel();
        let _ = self.tx.send(Command::ToggleAntiWarp { respond_to: tx });
        rx.await.unwrap()
    }

    fn for_tx(tx: mpsc::UnboundedSender<Command>) -> Self {
        Self { tx }
    }

    pub async fn get_character(&self) -> Character {
        let (tx, rx) = oneshot::channel();
        let _ = self.tx.send(Command::GetCharacter(tx));
        rx.await.unwrap()
    }

    pub fn set_character(&self, character: Character) {
        let _ = self.tx.send(Command::SetCharacter(character));
    }

    pub async fn get_id(&self) -> EOShort {
        let (tx, rx) = oneshot::channel();
        let _ = self.tx.send(Command::GetId(tx));
        rx.await.unwrap()
    }

    pub async fn set_id(&self, player_id: EOShort) {
        let (tx, rx) = oneshot::channel();
        let _ = self.tx.send(Command::SetId {
            respond_to: tx,
            id: player_id,
        });
        rx.await.unwrap();
    }

    pub async fn set_initial_sequence(&self, seq_bytes: [EOByte; 2]) {
        let (tx, rx) = oneshot::channel();
        let _ = self.tx.send(Command::SetInitialSequence {
            respond_to: tx,
            s1: seq_bytes[0],
            s2: seq_bytes[1],
        });
        rx.await.unwrap();
    }

    pub async fn set_encryption_keys(
        &self,
        server_encryption_key: EOShort,
        client_encryption_key: EOShort,
    ) {
        let (tx, rx) = oneshot::channel();
        let _ = self.tx.send(Command::SetEncryptionKeys {
            respond_to: tx,
            server_encryption_key,
            client_encryption_key,
        });
        rx.await.unwrap();
    }

    pub async fn remember_challenge(&self, challenge: EOThree) {
        let (tx, rx) = oneshot::channel();
        let _ = self.tx.send(Command::RememberChallenge {
            respond_to: tx,
            challenge,
        });
        rx.await.unwrap();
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

    pub async fn set_client_encryption_modifier(&self, modifier: EOShort) {
        let (tx, rx) = oneshot::channel();
        let _ = self.tx.send(Command::SetClientEncryptionModifier {
            respond_to: tx,
            modifier,
        });
        rx.await.unwrap();
    }

    pub async fn set_server_encryption_modifier(&self, modifier: EOShort) {
        let (tx, rx) = oneshot::channel();
        let _ = self.tx.send(Command::SetServerEncryptionModifier {
            respond_to: tx,
            modifier,
        });
        rx.await.unwrap();
    }

    pub async fn warp_back(&self) -> String {
        let (tx, rx) = oneshot::channel();
        let _ = self.tx.send(Command::WarpBack { respond_to: tx });
        rx.await.unwrap()
    }

    pub async fn set_last_warp(&self, map_id: EOShort, session_id: EOShort) {
        let (tx, rx) = oneshot::channel();
        let _ = self.tx.send(Command::SetLastWarp {
            respond_to: tx,
            map_id,
            session_id,
        });
        rx.await.unwrap();
    }

    pub async fn fake_warp(&self, map_id: EOShort, coords: Coords) {
        let (tx, rx) = oneshot::channel();
        let _ = self.tx.send(Command::FakeWarp {
            respond_to: tx,
            map_id,
            coords,
        });
        rx.await.unwrap();
    }

    pub async fn return_from_fake_warp(&self) {
        let (tx, rx) = oneshot::channel();
        let _ = self.tx.send(Command::ReturnFromFakeWap(tx));
        rx.await.unwrap();
    }

    pub async fn get_sleeping(&self) -> bool {
        let (tx, rx) = oneshot::channel();
        let _ = self.tx.send(Command::GetSleeping(tx));
        rx.await.unwrap()
    }

    pub async fn sleep(&self) {
        let (tx, rx) = oneshot::channel();
        let _ = self.tx.send(Command::Sleep(tx));
        rx.await.unwrap();
    }

    pub async fn wake(&self) {
        let (tx, rx) = oneshot::channel();
        let _ = self.tx.send(Command::Wake(tx));
        rx.await.unwrap();
    }

    pub async fn update_nearby_info(&self, nearby: NearbyInfo) {
        let (tx, rx) = oneshot::channel();
        let _ = self.tx.send(Command::UpdateNearbyInfo {
            respond_to: tx,
            nearby,
        });
        rx.await.unwrap();
    }
}

async fn run_player(mut player: Player, player_handle: PlayerHandle) {
    loop {
        if player.handling_client_packet || player.handling_server_packet {
            if let Some(command) = player.rx.recv().await {
                player.handle_command(command).await;
            }
            continue;
        }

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

        while let Some(packet) = player.client_queue.get_mut().pop_front() {
            player.handling_client_packet = true;
            let _ = tokio::task::Builder::new()
                .name("handle_client_packet")
                .spawn(handle_client_packet(packet, player_handle.clone()));
        }

        while let Some(packet) = player.server_queue.get_mut().pop_front() {
            player.handling_server_packet = true;
            let _ = tokio::task::Builder::new()
                .name("handle_server_packet")
                .spawn(handle_server_packet(packet, player_handle.clone()));
        }
    }
}
