use std::{cell::RefCell, collections::VecDeque};

use bytes::Bytes;
use chrono::{DateTime, Utc};
use eo::{
    data::{EOInt, EOShort, Serializeable, StreamBuilder},
    net::ClientSequencer,
    protocol::{client, NearbyInfo, PacketAction, PacketFamily},
};
use tokio::{net::TcpStream, sync::mpsc::UnboundedReceiver};

use crate::{
    bus::Bus,
    character::Character,
    world::WorldHandle,
    ws::{Message, WSHandle},
    SETTINGS,
};

use super::{Command, PlayerState};

#[derive(Debug)]
pub struct Warp {
    pub map_id: EOShort,
    pub session_id: EOShort,
}

pub struct Player {
    pub id: EOShort,
    pub ip: String,
    pub rx: UnboundedReceiver<Command>,
    pub client_queue: RefCell<VecDeque<Bytes>>,
    pub server_queue: RefCell<VecDeque<Bytes>>,
    pub client_bus: Bus,
    pub server_bus: Bus,
    pub sequencer: ClientSequencer,
    pub world: WorldHandle,
    pub state: PlayerState,
    pub character: Option<Character>,
    pub session_id: Option<EOShort>,
    pub handling_client_packet: bool,
    pub handling_server_packet: bool,
    pub last_warp: Option<Warp>,
    pub anti_warp: bool,
    pub sleeping: bool,
    pub nearby: NearbyInfo,
    pub web_sockets: Vec<WSHandle>,
    pub timestamp: Option<DateTime<Utc>>,
}

mod send_message_to_web_sockets;
mod send_to_client;
mod send_to_server;

impl Player {
    pub async fn new(
        id: EOShort,
        socket: TcpStream,
        rx: UnboundedReceiver<Command>,
        world: WorldHandle,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let ip = socket.peer_addr().unwrap().ip().to_string();
        let server_socket =
            TcpStream::connect(format!("{}:{}", SETTINGS.server.host, SETTINGS.server.port))
                .await
                .unwrap();

        Ok(Self {
            id,
            ip,
            rx,
            client_queue: RefCell::new(VecDeque::new()),
            server_queue: RefCell::new(VecDeque::new()),
            client_bus: Bus::new(socket, "Client".to_string()),
            server_bus: Bus::new(server_socket, "Server".to_string()),
            sequencer: ClientSequencer::default(),
            world,
            state: PlayerState::Uninitialized,
            character: None,
            session_id: None,
            handling_client_packet: false,
            handling_server_packet: false,
            last_warp: None,
            anti_warp: false,
            sleeping: false,
            nearby: NearbyInfo::default(),
            web_sockets: Vec::new(),
            timestamp: None,
        })
    }

    pub async fn handle_command(&mut self, command: Command) -> bool {
        match command {
            Command::GetTimestamp(respond_to) => {
                let _ = respond_to.send(self.timestamp);
            }
            Command::SetTimestamp(timestamp) => self.timestamp = Some(timestamp),
            Command::AddWebSocket { respond_to, ws } => {
                self.web_sockets.push(ws);
                if self.state != PlayerState::Uninitialized {
                    self.send_message_to_web_sockets(Message::SetPlayerId { id: self.id });

                    if let Some(warp) = self.last_warp.as_ref() {
                        self.send_message_to_web_sockets(Message::SetMapId { id: warp.map_id });
                    }

                    self.send_to_server(
                        PacketAction::Request,
                        PacketFamily::Refresh,
                        Bytes::from(vec![0xFF]),
                    )
                    .await;
                }
                let _ = respond_to.send(());
            }
            Command::SendMessageToWebSockets { message } => {
                self.send_message_to_web_sockets(message);
            }
            Command::Close(reason) => {
                self.client_queue.borrow_mut().clear();
                self.server_queue.borrow_mut().clear();
                self.world.drop_player(self.id).await;

                info!("player connection closed: {:?}", reason);
                return false;
            }
            Command::SendToClient(action, family, data) => {
                self.send_to_client(action, family, data).await;
            }
            Command::SendToServer(action, family, data) => {
                self.send_to_server(action, family, data).await;
            }
            Command::SetHandlingClientPacket {
                respond_to,
                handling_client_packet,
            } => {
                self.handling_client_packet = handling_client_packet;
                let _ = respond_to.send(());
            }
            Command::SetHandlingServerPacket {
                respond_to,
                handling_server_packet,
            } => {
                self.handling_server_packet = handling_server_packet;
                let _ = respond_to.send(());
            }
            Command::SetId { respond_to, id } => {
                self.world.update_player_id(self.id, id).await;
                self.id = id;
                let _ = respond_to.send(());
            }
            Command::SetEncodeMultiples {
                respond_to,
                encode_multiple,
                decode_multiple,
            } => {
                self.client_bus
                    .packet_processor
                    .set_multiples(decode_multiple, encode_multiple);
                self.server_bus
                    .packet_processor
                    .set_multiples(encode_multiple, decode_multiple);

                let _ = respond_to.send(());
            }
            Command::SetInitialSequence { respond_to, s1, s2 } => {
                self.sequencer.set_init_sequence(s1 as EOInt, s2 as EOInt);
                let _ = respond_to.send(());
            }
            Command::SetState(state) => self.state = state,
            Command::SetPingSequence { respond_to, s1, s2 } => {
                self.sequencer
                    .set_new_initial_sequence_number(s1 as EOInt, s2 as EOInt);
                let _ = respond_to.send(());
            }
            Command::SetLastWarp {
                respond_to,
                map_id,
                session_id,
            } => {
                self.last_warp = Some(Warp { map_id, session_id });
                let _ = respond_to.send(());
            }
            Command::WarpBack { respond_to } => match &self.last_warp {
                Some(warp) => {
                    let confirm = client::warp::Accept {
                        map_id: warp.map_id,
                        session_id: warp.session_id,
                    };

                    let mut builder = StreamBuilder::new();
                    confirm.serialize(&mut builder);

                    self.send_to_server(PacketAction::Accept, PacketFamily::Warp, builder.get())
                        .await;
                    let _ = respond_to.send("".to_string());
                }
                None => {
                    let _ = respond_to.send("You have to walk through a warp first".to_string());
                }
            },
            Command::GetAntiWarp { respond_to } => {
                let _ = respond_to.send(self.anti_warp);
            }
            Command::ToggleAntiWarp { respond_to } => {
                self.anti_warp = !self.anti_warp;
                let _ = respond_to.send(match self.anti_warp {
                    true => "Anti-warp enabled".to_string(),
                    false => "Anti-warp disabled".to_string(),
                });
            }
            Command::GetCharacter(respond_to) => match &self.character {
                Some(character) => {
                    let _ = respond_to.send(character.to_owned());
                }
                None => panic!("Character not set!"),
            },
            Command::SetCharacter(character) => self.character = Some(character),
            Command::GetId(respond_to) => {
                let _ = respond_to.send(self.id);
            }
        }

        true
    }
}
