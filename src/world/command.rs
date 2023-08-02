use bytes::Bytes;
use eo::{
    data::{EOChar, EOShort},
    protocol::{PacketAction, PacketFamily},
};
use tokio::sync::oneshot;

use crate::{player::PlayerHandle, ws::WSHandle};

#[derive(Debug)]
pub enum Command {
    AddPlayer {
        respond_to: oneshot::Sender<()>,
        player_id: EOShort,
        player: PlayerHandle,
    },
    DropPlayer {
        respond_to: oneshot::Sender<()>,
        player_id: EOShort,
    },
    GetRandomPlayerId {
        respond_to: oneshot::Sender<EOShort>,
    },
    UpdatePlayerId {
        respond_to: oneshot::Sender<()>,
        old_id: EOShort,
        new_id: EOShort,
    },
    AddWebSocket {
        respond_to: oneshot::Sender<()>,
        ws: WSHandle,
    },
    SendPacket {
        player_id: EOShort,
        family: PacketFamily,
        action: PacketAction,
        direction: EOChar,
        data: Bytes,
    },
}
