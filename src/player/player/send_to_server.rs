use bytes::{BufMut, Bytes, BytesMut};
use eo::protocol::{PacketAction, PacketFamily};

use super::Player;
impl Player {
    pub async fn send_to_server(
        &mut self,
        action: PacketAction,
        family: PacketFamily,
        data: Bytes,
    ) {
        let mut buf = BytesMut::with_capacity(data.len() + 1);
        let string = String::from_utf8_lossy(&data);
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
            debug!(
                "C->S ({:?}_{:?}): {:X?}\n{}",
                family,
                action,
                &data[..],
                string
            );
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
