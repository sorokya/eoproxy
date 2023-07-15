use bytes::Bytes;
use eo::protocol::{PacketAction, PacketFamily};

use super::Player;
impl Player {
    pub async fn send_to_client(
        &mut self,
        action: PacketAction,
        family: PacketFamily,
        data: Bytes,
    ) {
        let string = String::from_utf8_lossy(&data);
        let mut ignore = false;
        let is_ping = (family == PacketFamily::System && action == PacketAction::Syn3)
            || (family == PacketFamily::Security && action == PacketAction::Set);

        if is_ping {
            ignore = true;
        }

        if !ignore {
            debug!(
                "S->C ({:?}_{:?}): {:X?}\n{}",
                family,
                action,
                &data[..],
                string
            );
        }

        let _ = self
            .client_bus
            .send(action.to_byte(), family.to_byte(), data)
            .await;

        if let Some(modifier) = self.server_encryption_modifier {
            debug!("Updating encryption from server!");
            self.client_bus
                .packet_processor
                .update_encryption_from_server(modifier);
            self.server_bus
                .packet_processor
                .update_encryption_from_server(modifier);
            self.server_encryption_modifier = None;
        }
    }
}
