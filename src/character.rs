use eo::{
    data::{EOChar, EOInt, EOShort, EOThree},
    protocol::{
        AdminLevel, CharacterBaseStats, CharacterSecondaryStats, Direction, Gender, Item,
        PaperdollFull, SitState, Skin,
    },
};

#[derive(Debug, Default, Clone)]
pub struct Character {
    pub id: EOInt,
    pub name: String,
    pub title: String,
    pub gender: Gender,
    pub skin: Skin,
    pub direction: Direction,
    pub sit_state: SitState,
    pub hidden: bool,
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
impl Character {
    pub fn set_direction_sitting_hidden(&mut self, direction_sitting_hidden: EOChar) {
        let mut value = direction_sitting_hidden;

        if value >= 40 {
            self.hidden = true;
            value -= 40;
        }

        if value >= 20 {
            self.sit_state = SitState::Chair;
            value -= 20;
        }

        if value >= 10 {
            self.sit_state = SitState::Floor;
            value -= 10;
        }

        self.direction = Direction::from_char(value).unwrap_or_default();
    }

    pub fn get_direction_sitting_hidden(&self) -> EOChar {
        let mut value = self.direction.to_char();

        if self.sit_state == SitState::Floor {
            value += 10;
        }

        if self.sit_state == SitState::Chair {
            value += 20;
        }

        if self.hidden {
            value += 40;
        }

        value
    }

    pub fn get_gender_skin(&self) -> EOChar {
        let mut value = self.skin.to_char();

        if self.gender == Gender::Male {
            value += 124;
        }

        value
    }

    pub fn set_gender_skin(&mut self, gender_skin: EOChar) {
        let mut value = gender_skin;
        if value >= 124 {
            self.gender = Gender::Male;
            value -= 124;
        }

        self.skin = Skin::from_char(value).unwrap();
    }
}
