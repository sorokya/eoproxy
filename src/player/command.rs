use bytes::Bytes;
use eo::protocol::{PacketAction, PacketFamily};

#[derive(Debug)]
pub enum Command {
    Close(String),
    SendToClient(PacketAction, PacketFamily, Bytes),
    SendToServer(PacketAction, PacketFamily, Bytes),
}
