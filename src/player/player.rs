use std::{cell::RefCell, collections::VecDeque};

use bytes::Bytes;
use eo::data::EOShort;
use tokio::{net::TcpStream, sync::mpsc::UnboundedReceiver};

use crate::{bus::Bus, character::Character, SETTINGS};

use super::{Command, PlayerState};

#[derive(Debug)]
pub struct Player {
    pub id: Option<EOShort>,
    pub ip: String,
    pub rx: UnboundedReceiver<Command>,
    pub client_queue: RefCell<VecDeque<Bytes>>,
    pub server_queue: RefCell<VecDeque<Bytes>>,
    pub client_bus: Bus,
    pub server_bus: Bus,
    pub state: PlayerState,
    pub character: Option<Character>,
    pub session_id: Option<EOShort>,
    pub busy: bool,
}

impl Player {
    pub async fn new(
        socket: TcpStream,
        rx: UnboundedReceiver<Command>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let ip = socket.peer_addr().unwrap().ip().to_string();
        let server_socket =
            TcpStream::connect(format!("{}:{}", SETTINGS.server.host, SETTINGS.server.port))
                .await
                .unwrap();

        Ok(Self {
            id: None,
            ip,
            rx,
            client_queue: RefCell::new(VecDeque::new()),
            server_queue: RefCell::new(VecDeque::new()),
            client_bus: Bus::new(socket, "Client".to_string()),
            server_bus: Bus::new(server_socket, "Server".to_string()),
            state: PlayerState::Uninitialized,
            character: None,
            session_id: None,
            busy: false,
        })
    }

    pub async fn handle_command(&mut self, command: Command) -> bool {
        match command {
            Command::Close(reason) => {
                self.client_queue.borrow_mut().clear();
                self.server_queue.borrow_mut().clear();

                info!("player connection closed: {:?}", reason);
                return false;
            }
            Command::SendToClient(action, family, data) => {
                let _ = self
                    .client_bus
                    .send(action.to_byte(), family.to_byte(), data)
                    .await;
            }
            Command::SendToServer(action, family, data) => {
                let _ = self
                    .server_bus
                    .send(action.to_byte(), family.to_byte(), data)
                    .await;
            }
        }

        true
    }
}
