use bytes::Bytes;
use chrono::Local;
use eo::{
    data::encode_number,
    protocol::{PacketAction, PacketFamily},
};

use crate::{utils::pretty_print_packet, ws::Message};

use super::Player;
impl Player {
    pub async fn send_to_client(
        &mut self,
        action: PacketAction,
        family: PacketFamily,
        data: Bytes,
    ) {
        if data.len() < 1000 {
            let id_encoded = encode_number(self.id as u32);
            let now = Local::now();
            println!(
                "{} PID: [{:X} {:X}] [S->C] {:?}_{:?}",
                now.format("%H:%M:%S.%3f"),
                id_encoded[0],
                id_encoded[1],
                family,
                action
            );
            pretty_print_packet(&data);
            self.send_message_to_web_sockets(Message::LogPacket {
                timestamp: now.format("%H:%M:%S.%3f").to_string(),
                action: action.to_byte(),
                family: family.to_byte(),
                direction: 1,
                data: data.to_vec(),
            });
        }

        let _ = self
            .client_bus
            .send(action.to_byte(), family.to_byte(), data)
            .await;
    }
}
