use bytes::Bytes;
use eo::protocol::{PacketAction, PacketFamily};
use futures_util::SinkExt;
use tokio::{net::TcpStream, sync::mpsc::UnboundedReceiver};
use tokio_tungstenite::{tungstenite::Message, WebSocketStream};

use crate::world::WorldHandle;

use super::Command;

pub struct WS {
    pub rx: UnboundedReceiver<Command>,
    pub socket: WebSocketStream<TcpStream>,
    world: WorldHandle,
}

impl WS {
    pub fn new(
        rx: UnboundedReceiver<Command>,
        socket: WebSocketStream<TcpStream>,
        world: WorldHandle,
    ) -> Self {
        Self { rx, socket, world }
    }

    pub async fn handle_command(&mut self, command: Command) {
        match command {
            Command::SendMessage(message) => {
                let json = serde_json::to_string(&message).unwrap();
                let _ = self.socket.send(Message::Text(json)).await;
            }
        }
    }

    pub async fn handle_message(&mut self, message: &str) {
        debug!("ws recv: {}", message);
        let message: super::Message = match serde_json::from_str(message) {
            Ok(message) => message,
            Err(e) => {
                error!("Failed to parse json: {}", e);
                return;
            }
        };

        match message {
            super::Message::SendPacket {
                player_id,
                action,
                family,
                direction,
                data,
            } => {
                self.world.send_packet(
                    player_id,
                    PacketFamily::from_byte(family).unwrap(),
                    PacketAction::from_byte(action).unwrap(),
                    Bytes::from(data),
                    direction,
                );
            }
            _ => unimplemented!(),
        }
    }
}
