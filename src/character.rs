use eo::{
    data::{EOChar, EOInt, EOShort, EOThree},
    protocol::{
        AdminLevel, CharacterBaseStats, CharacterSecondaryStats, Gender, Item, PaperdollFull, Skin,
    },
};

#[derive(Debug, Default, Clone)]
pub struct Character {
    pub id: EOInt,
    pub name: String,
    pub title: String,
    pub gender: Gender,
    pub skin: Skin,
    pub hair_style: EOChar,
    pub hair_color: EOChar,
    pub guild_name: String,
    pub guild_rank_name: String,
    pub class_id: EOChar,
    pub guild_tag: String,
    pub admin_level: AdminLevel,
    pub paperdoll: PaperdollFull,
    pub inventory: Vec<Item>,
    pub level: EOShort,
    pub hp: EOThree,
    pub max_hp: EOThree,
    pub mp: EOThree,
    pub max_mp: EOThree,
    pub sp: EOThree,
    pub max_sp: EOThree,
    pub stat_points: EOShort,
    pub skill_points: EOShort,
    pub karma: EOShort,
    pub base_stats: CharacterBaseStats,
    pub secondary_stats: CharacterSecondaryStats,
}
