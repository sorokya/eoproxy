use bytes::{BufMut, Bytes, BytesMut};
use chrono::Local;
use eo::protocol::{PacketAction, PacketFamily};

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
        }

        let mut ignore = false;

        let is_ping = (family == PacketFamily::System && action == PacketAction::Syn2)
            || (family == PacketFamily::Security && action == PacketAction::Syn1);

        if is_ping {
            ignore = true;
        }

        if !ignore {
            let now = Local::now();
            println!(
                "{} [C->S] {:?}_{:?}",
                now.format("%H:%M:%S.%3f"),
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
        }

        buf.put(data);

        let _ = self
            .server_bus
            .send(action.to_byte(), family.to_byte(), buf.freeze())
            .await;

        if let Some(modifier) = self.client_encryption_modifier {
            self.client_bus
                .packet_processor
                .update_encryption_from_client(modifier);
            self.server_bus
                .packet_processor
                .update_encryption_from_client(modifier);
            self.client_encryption_modifier = None;
        }
    }
}
