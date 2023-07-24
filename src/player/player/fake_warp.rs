use eo::{
    data::{EOShort, Serializeable, StreamBuilder},
    protocol::{
        server, CharacterMapInfo, Coords, Direction, PacketAction, PacketFamily, PaperdollBahws,
        WarpAnimation, WarpType,
    },
};
use tokio::sync::oneshot;

use super::Player;
impl Player {
    pub async fn fake_warp(
        &mut self,
        map_id: EOShort,
        coords: Coords,
        respond_to: oneshot::Sender<()>,
    ) {
        let character = self.character.as_ref().unwrap();
        let update = server::map::Update {
            warp_type: WarpType::MapSwitch,
            map_id,
            channel: 1,
            unk1: 1,
            unk2: 1,
            animation: WarpAnimation::Admin,
            nearby: eo::protocol::NearbyInfo {
                num_characters: 1,
                characters: vec![CharacterMapInfo {
                    name: character.name.to_owned(),
                    id: self.id,
                    coords,
                    unk1: 0,
                    unk2: 0,
                    unk3: 0,
                    direction_sitting_hidden: character.get_direction_sitting_hidden(),
                    level: character.level,
                    unk4: 0,
                    gender_skin: character.get_gender_skin(),
                    hairstyle: character.hair_style,
                    haircolor: character.hair_color,
                    hp: character.hp,
                    max_hp: character.max_hp,
                    mp: character.mp,
                    max_mp: character.max_mp,
                    guild_tag: character.guild_tag.to_owned(),
                    paperdoll: PaperdollBahws {
                        boots: character.paperdoll.boots.id,
                        armor: character.paperdoll.armor.id,
                        hat: character.paperdoll.hat.id,
                        weapon: character.paperdoll.weapon.id,
                        shield: character.paperdoll.shield.id,
                        buddy_shoulder: character.paperdoll.buddy[0].id,
                        buddy_ground: character.paperdoll.buddy[1].id,
                        unk1: character.paperdoll.torch.id,
                    },
                }],
                ..Default::default()
            },
        };

        let mut builder = StreamBuilder::new();
        update.serialize(&mut builder);
        self.send_to_client(PacketAction::Update, PacketFamily::Map, builder.get())
            .await;

        self.sleeping = true;
        let _ = respond_to.send(());
    }
}
