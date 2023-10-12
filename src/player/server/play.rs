use bytes::Bytes;
use eo::{
    data::{EOShort, Serializeable, StreamBuilder, StreamReader},
    protocol::{
        server::play::{Confirm, Result, ResultData},
        AdminLevel, PacketAction, PacketFamily,
    },
};

use crate::{
    player::{PlayerHandle, PlayerState},
    utils::{nearby_to_ws_message, pretty_print_packet},
};

pub async fn confirm(player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    debug!("{:X?}", &data[..]);
    pretty_print_packet(&data);

    let mut confirm = Confirm::default();
    confirm.deserialize(&reader);

    debug!("{:?}", confirm);

    player.set_state(PlayerState::Playing);

    let player_id = player.get_id().await;
    let mut character = player.get_character().await;
    player.send_message_to_web_sockets(nearby_to_ws_message(&confirm.nearby));
    if let Some(player_character) = confirm.nearby.characters.iter().find(|c| c.id == player_id) {
        character.hair_style = player_character.hairstyle;
        character.hair_color = player_character.haircolor;
        character.set_direction_sitting_hidden(player_character.direction_sitting_hidden);
        character.set_gender_skin(player_character.gender_skin);
    }

    character.paperdoll = confirm.paperdoll.clone();

    player.set_character(character);

    player
        .set_server_encryption_modifier(confirm.server_encryption_modifier as EOShort)
        .await;

    // player.send_to_server(
    //     PacketAction::Switch,
    //     PacketFamily::Chat,
    //     Bytes::from(vec![0x79]),
    // );

    let mut builder = StreamBuilder::new();
    confirm.serialize(&mut builder);
    builder.get()
}

pub async fn result(player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    let mut result = Result::default();
    result.deserialize(&reader);

    if let ResultData::Ok(data) = result.data {
        let mut spoofed_data = data.clone();
        spoofed_data.login_message = 1;
        spoofed_data.admin = AdminLevel::HighGameMaster;

        player.set_last_warp(spoofed_data.map_id, 0).await;
        player.send_message_to_web_sockets(crate::ws::Message::SetMapId {
            id: spoofed_data.map_id,
        });

        player.set_character(crate::character::Character {
            id: spoofed_data.character_id,
            name: spoofed_data.name.to_owned(),
            title: spoofed_data.title.to_owned(),
            guild_name: spoofed_data.guild_name.to_owned(),
            guild_rank_name: spoofed_data.guild_rank_name.to_owned(),
            class_id: spoofed_data.class_id,
            guild_tag: spoofed_data.guild_tag.to_owned(),
            admin_level: spoofed_data.admin,
            ..Default::default()
        });

        result.data = ResultData::Ok(spoofed_data);
    }

    debug!("{:?}", result);

    let mut builder = StreamBuilder::new();
    result.serialize(&mut builder);
    builder.get()
}
