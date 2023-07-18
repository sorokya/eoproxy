use std::collections::HashMap;

use eo::data::EOShort;
use rand::Rng;
use tokio::sync::mpsc::UnboundedReceiver;

use crate::{player::PlayerHandle, ws::WSHandle};

use super::Command;

pub struct World {
    pub players: HashMap<EOShort, PlayerHandle>,
    pub rx: UnboundedReceiver<Command>,
    pub web_sockets: Vec<WSHandle>,
}

impl World {
    pub fn new(rx: UnboundedReceiver<Command>) -> Self {
        Self {
            players: HashMap::new(),
            rx,
            web_sockets: Vec::new(),
        }
    }

    pub async fn handle_command(&mut self, command: Command) {
        match command {
            Command::AddPlayer {
                respond_to,
                player_id,
                player,
            } => {
                for ws in &self.web_sockets {
                    player.add_web_socket(ws.clone()).await;
                }
                self.players.insert(player_id, player.clone());
                let _ = respond_to.send(());
            }
            Command::DropPlayer {
                respond_to,
                player_id,
            } => {
                self.players.remove(&player_id);
                let _ = respond_to.send(());
            }
            Command::GetRandomPlayerId { respond_to } => {
                let mut rng = rand::thread_rng();
                let _ = respond_to.send(rng.gen_range(1000..3000));
            }
            Command::UpdatePlayerId {
                respond_to,
                old_id,
                new_id,
            } => {
                let player = self.players.remove(&old_id).unwrap();
                self.players.insert(new_id, player);
                let _ = respond_to.send(());
            }
            Command::AddWebSocket { respond_to, ws } => {
                for player in self.players.values() {
                    player.add_web_socket(ws.clone()).await;
                }
                self.web_sockets.push(ws);
                let _ = respond_to.send(());
            }
        }
    }
}
