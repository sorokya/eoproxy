use bytes::Bytes;
use eo::{
    data::EOShort,
    protocol::{PacketAction, PacketFamily},
};
use tokio::{net::TcpStream, sync::mpsc};

use super::{Command, Player, handle_client_packet, handle_server_packet};

#[derive(Debug, Clone)]
pub struct PlayerHandle {
    tx: mpsc::UnboundedSender<Command>,
}

impl PlayerHandle {
    pub async fn new(id: EOShort, socket: TcpStream) -> Result<Self, Box<dyn std::error::Error>> {
        let (tx, rx) = mpsc::unbounded_channel();

        let player = Player::new(socket, rx).await?;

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

    fn for_tx(tx: mpsc::UnboundedSender<Command>) -> Self {
        Self { tx }
    }
}

async fn run_player(mut player: Player, player_handle: PlayerHandle) {
    loop {
        tokio::select! {
            result = player.client_bus.recv() => match result {
                Some(Ok(packet)) => {
                    trace!("C->S {:X?}", &packet[..]);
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
    }
}
