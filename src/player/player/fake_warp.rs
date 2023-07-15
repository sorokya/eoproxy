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
    pub async fn fake_warp(&mut self, map_id: EOShort, respond_to: oneshot::Sender<()>) {
        let character = self.character.as_ref().unwrap();
        let update = server::map::Update {
            warp_type: WarpType::MapSwitch,
            map_id,
            unk1: 1,
            unk2: 1,
            unk3: 1,
            animation: WarpAnimation::Admin,
            nearby: eo::protocol::NearbyInfo {
                num_characters: 1,
                characters: vec![CharacterMapInfo {
                    name: character.name.to_owned(),
                    id: self.id,
                    coords: Coords { x: 0, y: 0 },
                    unk1: 0,
                    unk2: 0,
                    unk3: 0,
                    direction: Direction::Down,
                    level: character.level,
                    gender: character.gender,
                    skin: character.skin,
                    hairstyle: character.hair_style,
                    haircolor: character.hair_color,
                    hp: character.hp,
                    max_hp: character.max_hp,
                    mp: character.mp,
                    max_mp: character.max_mp,
                    guild_tag: character.guild_tag.to_owned(),
                    paperdoll: PaperdollBahws {
                        boots: 0,
                        armor: 0,
                        hat: 0,
                        weapon: 0,
                        shield: 0,
                        buddy_shoulder: 0,
                        buddy_ground: 0,
                        unk1: 0,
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
