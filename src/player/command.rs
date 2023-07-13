use bytes::Bytes;
use eo::{
    data::{EOByte, EOChar, EOInt, EOShort, EOThree},
    protocol::{PacketAction, PacketFamily},
};
use tokio::sync::oneshot;

use super::PlayerState;

#[derive(Debug)]
pub enum Command {
    Close(String),
    IncrementExtraParam {
        respond_to: oneshot::Sender<()>,
        amount: EOInt,
    },
    RememberChallenge {
        respond_to: oneshot::Sender<()>,
        challenge: EOThree,
    },
    SendToClient(PacketAction, PacketFamily, Bytes, oneshot::Sender<()>),
    SendToServer(PacketAction, PacketFamily, Bytes, oneshot::Sender<()>),
    SetHandlingClientPacket {
        respond_to: oneshot::Sender<()>,
        handling_client_packet: bool,
    },
    SetHandlingServerPacket {
        respond_to: oneshot::Sender<()>,
        handling_server_packet: bool,
    },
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
}
