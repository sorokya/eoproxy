use bytes::Bytes;
use eo::{
    data::{Serializeable, StreamBuilder, StreamReader},
    protocol::{
        server::login::{Confirm, ConfirmData},
        AdminLevel,
    },
};

use crate::player::{PlayerHandle, PlayerState};

pub async fn confirm(player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    let mut confirm = Confirm::default();
    confirm.deserialize(&reader);

    if let ConfirmData::Ok(data) = confirm.data {
        let mut spoofed_data = data.clone();
        for character in &mut spoofed_data.characters {
            character.admin = AdminLevel::HighGameMaster;
        }
        confirm.data = ConfirmData::Ok(spoofed_data);
    }

    debug!("{:?}", confirm);

    player.set_state(PlayerState::LoggedIn);

    let mut builder = StreamBuilder::new();
    confirm.serialize(&mut builder);
    builder.get()
}
