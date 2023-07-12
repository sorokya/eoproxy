use bytes::Bytes;

use super::PlayerHandle;

pub async fn handle_server_packet(
  packet: Bytes,
  player: PlayerHandle,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
  Ok(())
}