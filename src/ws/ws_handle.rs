use tokio::{
    net::TcpStream,
    sync::mpsc::{unbounded_channel, UnboundedSender},
};
use tokio_tungstenite::WebSocketStream;

use super::{Command, Message, WS};

#[derive(Debug, Clone)]
pub struct WSHandle {
    tx: UnboundedSender<Command>,
}

impl WSHandle {
    pub fn new(socket: WebSocketStream<TcpStream>) -> Self {
        let (tx, rx) = unbounded_channel();
        let ws = WS::new(rx, socket);
        tokio::spawn(run_ws(ws));

        Self { tx }
    }

    pub fn send_message(&self, message: Message) {
        let _ = self.tx.send(Command::SendMessage(message));
    }
}

async fn run_ws(mut ws: WS) {
    loop {
        if let Some(command) = ws.rx.recv().await {
            ws.handle_command(command).await;
        }
    }
}
