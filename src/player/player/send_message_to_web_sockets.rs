use crate::ws::Message;

use super::Player;
impl Player {
    pub fn send_message_to_web_sockets(&mut self, message: Message) {
        for ws in &self.web_sockets {
            ws.send_message(message.clone());
        }
    }
}
