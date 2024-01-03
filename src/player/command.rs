use bytes::Bytes;
use chrono::{DateTime, Utc};
use eo::{
    data::{EOByte, EOChar, EOShort},
    protocol::{PacketAction, PacketFamily},
};
use tokio::sync::oneshot;

use crate::{
    character::Character,
    ws::{Message, WSHandle},
};

use super::PlayerState;

#[derive(Debug)]
pub enum Command {
    AddWebSocket {
        respond_to: oneshot::Sender<()>,
        ws: WSHandle,
    },
    SendMessageToWebSockets {
        message: Message,
    },
    Close(String),
    SendToClient(PacketAction, PacketFamily, Bytes),
    SendToServer(PacketAction, PacketFamily, Bytes),
    SetHandlingClientPacket {
        respond_to: oneshot::Sender<()>,
        handling_client_packet: bool,
    },
    SetHandlingServerPacket {
        respond_to: oneshot::Sender<()>,
        handling_server_packet: bool,
    },
    GetCharacter(oneshot::Sender<Character>),
    SetCharacter(Character),
    GetId(oneshot::Sender<EOShort>),
    SetTimestamp(DateTime<Utc>),
    GetTimestamp(oneshot::Sender<Option<DateTime<Utc>>>),
    SetId {
        respond_to: oneshot::Sender<()>,
        id: EOShort,
    },
    SetEncodeMultiples {
        respond_to: oneshot::Sender<()>,
        encode_multiple: EOByte,
        decode_multiple: EOByte,
    },
    SetInitialSequence {
        respond_to: oneshot::Sender<()>,
        s1: EOByte,
        s2: EOByte,
    },
    SetState(PlayerState),
    SetPingSequence {
        respond_to: oneshot::Sender<()>,
        s1: EOShort,
        s2: EOChar,
    },
    SetLastWarp {
        respond_to: oneshot::Sender<()>,
        map_id: EOShort,
        session_id: EOShort,
    },
    GetAntiWarp {
        respond_to: oneshot::Sender<bool>,
    },
    ToggleAntiWarp {
        respond_to: oneshot::Sender<String>,
    },
    WarpBack {
        respond_to: oneshot::Sender<String>,
    },
}
