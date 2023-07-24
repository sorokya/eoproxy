use bytes::Bytes;
use eo::{
    data::{EOByte, EOChar, EOInt, EOShort, EOThree},
    protocol::{Coords, NearbyInfo, PacketAction, PacketFamily},
};
use tokio::sync::oneshot;

use crate::{
    character::Character,
    ws::{Message, WSHandle},
};

use super::PlayerState;

#[derive(Debug)]
pub enum Command {
    RequestMap(EOShort),
    AddWebSocket {
        respond_to: oneshot::Sender<()>,
        ws: WSHandle,
    },
    SendMessageToWebSockets {
        message: Message,
    },
    Close(String),
    IncrementExtraParam {
        respond_to: oneshot::Sender<()>,
        amount: EOInt,
    },
    RememberChallenge {
        respond_to: oneshot::Sender<()>,
        challenge: EOThree,
    },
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
    SetId {
        respond_to: oneshot::Sender<()>,
        id: EOShort,
    },
    SetInitialSequence {
        respond_to: oneshot::Sender<()>,
        s1: EOByte,
        s2: EOByte,
    },
    SetEncryptionKeys {
        respond_to: oneshot::Sender<()>,
        server_encryption_key: EOShort,
        client_encryption_key: EOShort,
    },
    SetState(PlayerState),
    SetPingSequence {
        respond_to: oneshot::Sender<()>,
        s1: EOShort,
        s2: EOChar,
    },
    SetClientEncryptionModifier {
        respond_to: oneshot::Sender<()>,
        modifier: EOShort,
    },
    SetServerEncryptionModifier {
        respond_to: oneshot::Sender<()>,
        modifier: EOShort,
    },
    SetLastWarp {
        respond_to: oneshot::Sender<()>,
        map_id: EOShort,
        session_id: EOShort,
    },
    GetSleeping(oneshot::Sender<bool>),
    Sleep(oneshot::Sender<()>),
    Wake(oneshot::Sender<()>),
    FakeWarp {
        respond_to: oneshot::Sender<()>,
        map_id: EOShort,
        coords: Coords,
    },
    ReturnFromFakeWap(oneshot::Sender<()>),
    GetAntiWarp {
        respond_to: oneshot::Sender<bool>,
    },
    ToggleAntiWarp {
        respond_to: oneshot::Sender<String>,
    },
    WarpBack {
        respond_to: oneshot::Sender<String>,
    },
    UpdateNearbyInfo {
        respond_to: oneshot::Sender<()>,
        nearby: NearbyInfo,
    },
}
