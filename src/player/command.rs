use bytes::Bytes;
use eo::{
    data::{EOByte, EOChar, EOShort, EOThree},
    protocol::{PacketAction, PacketFamily},
};
use tokio::sync::oneshot;

use super::PlayerState;

#[derive(Debug)]
pub enum Command {
    Close(String),
    RememberChallenge(EOThree),
    SendToClient(PacketAction, PacketFamily, Bytes),
    SendToServer(PacketAction, PacketFamily, Bytes),
    SetBusy(bool),
    SetId(EOShort),
    SetInitialSequence {
        s1: EOByte,
        s2: EOByte,
    },
    SetEncryptionKeys {
        server_encryption_key: EOShort,
        client_encryption_key: EOShort,
    },
    SetState(PlayerState),
    SetPingSequence {
        respond_to: oneshot::Sender<()>,
        s1: EOShort,
        s2: EOChar,
    },
    SetClientEncryptionModifier(EOShort),
    SetServerEncryptionModifier(EOShort),
}
