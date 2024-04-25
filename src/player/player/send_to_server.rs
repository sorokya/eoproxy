use bytes::{BufMut, Bytes, BytesMut};
use chrono::Local;
use eo::{
    data::{decode_number, encode_number},
    protocol::{PacketAction, PacketFamily},
};

use crate::{utils::pretty_print_packet, ws::Message};

use super::Player;
impl Player {
    pub async fn send_to_server(
        &mut self,
        action: PacketAction,
        family: PacketFamily,
        data: Bytes,
    ) {
        let mut buf = BytesMut::with_capacity(data.len() + 1);
        if action != PacketAction::Init && family != PacketFamily::Init {
            let sequence_bytes = self.sequencer.get_sequence_bytes();
            buf.put_u8(sequence_bytes[0]);
            debug!("Proxy sequence: {}", decode_number(&sequence_bytes[0..1]));
        }

        let now = Local::now();
        let id_encoded = encode_number(self.id as u32);
        println!(
            "{} PID: [{:X} {:X}] [C->S] {:?}_{:?}",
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
            direction: 0,
            data: data.to_vec(),
        });

        buf.put(data);

        let _ = self
            .server_bus
            .send(action.to_byte(), family.to_byte(), buf.freeze())
            .await;
    }
}
