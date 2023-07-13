use std::collections::HashMap;

use eo::data::EOShort;
use rand::Rng;
use tokio::sync::mpsc::UnboundedReceiver;

use crate::player::PlayerHandle;

use super::Command;

#[derive(Debug)]
pub struct World {
    pub players: HashMap<EOShort, PlayerHandle>,
    pub rx: UnboundedReceiver<Command>,
}

impl World {
    pub fn new(rx: UnboundedReceiver<Command>) -> Self {
        Self {
            players: HashMap::new(),
            rx,
        }
    }

    pub async fn handle_command(&mut self, command: Command) {
        match command {
            Command::AddPlayer {
                respond_to,
                player_id,
                player,
            } => {
                self.players.insert(player_id, player);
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
        }
    }
}
