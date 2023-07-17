use bytes::Bytes;
use chrono::Local;
use eo::protocol::{PacketAction, PacketFamily};

use crate::utils::pretty_print_packet;

use super::Player;
impl Player {
    pub async fn send_to_client(
        &mut self,
        action: PacketAction,
        family: PacketFamily,
        data: Bytes,
    ) {
        let mut ignore = false;
        let is_ping = (family == PacketFamily::System && action == PacketAction::Syn3)
            || (family == PacketFamily::Security && action == PacketAction::Set);

        if is_ping {
            ignore = true;
        }

        if !ignore && data.len() < 1000 {
            let now = Local::now();
            println!(
                "{} [S->C] {:?}_{:?}",
                now.format("%H:%M:%S.%3f"),
                family,
                action
            );
            pretty_print_packet(&data);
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
