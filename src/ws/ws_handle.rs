use futures_util::StreamExt;
use tokio::{
    net::TcpStream,
    sync::mpsc::{unbounded_channel, UnboundedSender},
};
use tokio_tungstenite::WebSocketStream;

use crate::world::WorldHandle;

use super::{Command, Message, WS};

#[derive(Debug, Clone)]
pub struct WSHandle {
    tx: UnboundedSender<Command>,
}

impl WSHandle {
    pub fn new(socket: WebSocketStream<TcpStream>, world: WorldHandle) -> Self {
        let (tx, rx) = unbounded_channel();
        let ws = WS::new(rx, socket, world);
        tokio::spawn(run_ws(ws));

        Self { tx }
    }

    pub fn send_message(&self, message: Message) {
        let _ = self.tx.send(Command::SendMessage(message));
    }
}

async fn run_ws(mut ws: WS) {
    loop {
        tokio::select! {
            Some(message) = ws.socket.next() => match message {
                Ok(tokio_tungstenite::tungstenite::Message::Text(message)) => ws.handle_message(&message).await,
                Ok(_) => {},
                Err(_) => {},
            },
            Some(command) = ws.rx.recv() => {
                ws.handle_command(command).await;
            }
        }
    }
}
