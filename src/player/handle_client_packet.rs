use bytes::Bytes;
use eo::{
    data::StreamReader,
    protocol::{PacketAction, PacketFamily},
};

use super::PlayerHandle;

pub async fn handle_client_packet(
    packet: Bytes,
    player: PlayerHandle,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let string = String::from_utf8_lossy(&packet);

    let reader = StreamReader::new(packet.clone());
    reader.seek(2);

    let action = packet[0];
    let family = packet[1];

    let action_str = match PacketAction::from_byte(action) {
        Some(action) => format!("{:?}", action),
        None => format!("{}", action),
    };

    let family_str = match PacketFamily::from_byte(family) {
        Some(family) => format!("{:?}", family),
        None => format!("{}", family),
    };

    debug!(
        "C->S ({}_{}): {:X?}\n{}",
        family_str,
        action_str,
        &packet[..],
        string
    );

    Ok(())
}

