use futures_util::SinkExt;
use tokio::{net::TcpStream, sync::mpsc::UnboundedReceiver};
use tokio_tungstenite::{tungstenite::Message, WebSocketStream};

use super::Command;

pub struct WS {
    pub rx: UnboundedReceiver<Command>,
    pub socket: WebSocketStream<TcpStream>,
}

impl WS {
    pub fn new(rx: UnboundedReceiver<Command>, socket: WebSocketStream<TcpStream>) -> Self {
        Self { rx, socket }
    }

    pub async fn handle_command(&mut self, command: Command) {
        match command {
            Command::SendMessage(message) => {
                let json = serde_json::to_string(&message).unwrap();
                debug!("Sending: {}", json);
                let _ = self.socket.send(Message::Text(json)).await;
            }
        }
    }
}
