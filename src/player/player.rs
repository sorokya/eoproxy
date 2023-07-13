use std::{cell::RefCell, collections::VecDeque};

use bytes::{BufMut, Bytes, BytesMut};
use eo::{
    data::{decode_number, EOInt, EOShort},
    net::ClientSequencer,
    protocol::{PacketAction, PacketFamily},
};
use tokio::{net::TcpStream, sync::mpsc::UnboundedReceiver};

use crate::{bus::Bus, character::Character, world::WorldHandle, SETTINGS};

use super::{Command, PlayerState};

#[derive(Debug)]
pub struct Player {
    pub id: EOShort,
    pub ip: String,
    pub rx: UnboundedReceiver<Command>,
    pub client_queue: RefCell<VecDeque<Bytes>>,
    pub server_queue: RefCell<VecDeque<Bytes>>,
    pub client_bus: Bus,
    pub server_bus: Bus,
    pub sequencer: ClientSequencer,
    pub extra_param: Option<EOInt>,
    pub client_encryption_modifier: Option<EOShort>,
    pub server_encryption_modifier: Option<EOShort>,
    pub world: WorldHandle,
    pub state: PlayerState,
    pub character: Option<Character>,
    pub session_id: Option<EOShort>,
    pub busy: bool,
}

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
            extra_param: None,
            server_encryption_modifier: None,
            client_encryption_modifier: None,
            world,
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
                self.world.drop_player(self.id).await;

                info!("player connection closed: {:?}", reason);
                return false;
            }
            Command::SendToClient(action, family, data) => {
                let string = String::from_utf8_lossy(&data);
                debug!(
                    "S->C ({:?}_{:?}): {:X?}\n{}",
                    family,
                    action,
                    &data[..],
                    string
                );

                let _ = self
                    .client_bus
                    .send(action.to_byte(), family.to_byte(), data)
                    .await;
            }
            Command::SendToServer(action, family, data) => {
                let mut buf = BytesMut::with_capacity(data.len() + 1);
                let string = String::from_utf8_lossy(&data);
                if action != PacketAction::Init && family != PacketFamily::Init {
                    let sequence_bytes = self.sequencer.get_sequence_bytes();
                    buf.put_u8(sequence_bytes[0]);
                    trace!("Sequence: {}", decode_number(&sequence_bytes));
                }

                debug!(
                    "C->S ({:?}_{:?}): {:X?}\n{}",
                    family,
                    action,
                    &data[..],
                    string
                );

                buf.put(data);

                let _ = self
                    .server_bus
                    .send(action.to_byte(), family.to_byte(), buf.freeze())
                    .await;
            }
            Command::SetBusy(busy) => {
                self.busy = busy;
            }
            Command::SetId(player_id) => {
                self.world.update_player_id(self.id, player_id).await;
                self.id = player_id;
            }
            Command::SetInitialSequence { s1, s2 } => {
                self.sequencer.set_init_sequence(s1 as EOInt, s2 as EOInt);
            }
            Command::SetEncryptionKeys {
                server_encryption_key,
                client_encryption_key,
            } => {
                self.client_bus
                    .packet_processor
                    .set_keys_from_init(server_encryption_key, client_encryption_key);
                self.server_bus
                    .packet_processor
                    .set_keys_from_init(server_encryption_key, client_encryption_key);
            }
            Command::RememberChallenge(challenge) => {
                self.client_bus.packet_processor.set_challenge(challenge);
                self.server_bus.packet_processor.set_challenge(challenge);
                self.extra_param = Some(challenge % 252);
            }
            Command::SetState(state) => self.state = state,
            Command::SetPingSequence { respond_to, s1, s2 } => {
                self.sequencer
                    .set_new_initial_sequence_number(s1 as EOInt, s2 as EOInt);
                let _ = respond_to.send(());
            }
            Command::SetClientEncryptionModifier(value) => {
                self.client_encryption_modifier = Some(value)
            }
            Command::SetServerEncryptionModifier(value) => {
                self.server_encryption_modifier = Some(value)
            }
        }

        true
    }
}
