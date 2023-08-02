use eo::data::{EOChar, EOInt, EOShort, EOThree};

#[derive(Deserialize, Serialize, Debug, Clone)]
pub enum Message {
    AddNpc(WSNPC),
    AddCharacter(WSCharacter),
    AddItem(WSItem),
    SetPlayerId {
        id: EOShort,
    },
    SetMapId {
        id: EOShort,
    },
    SetNearbyInfo {
        characters: Vec<WSCharacter>,
        npcs: Vec<WSNPC>,
        items: Vec<WSItem>,
        gathering: Vec<WSGathering>,
    },
    CharacterMove {
        id: EOShort,
        x: EOChar,
        y: EOChar,
        direction: EOChar,
    },
    NpcMove {
        index: EOChar,
        x: EOChar,
        y: EOChar,
        direction: EOChar,
    },
    NpcDie(EOChar),
    RemoveCharacter(EOShort),
    RemoveItem(EOShort),
    NpcTakeHit {
        index: EOChar,
        percent: EOChar,
        damage: EOInt,
    },
    UpdateGatheringAmount {
        index: EOChar,
        amount: EOChar,
    },
    LogPacket {
        timestamp: String,
        action: EOChar,
        family: EOChar,
        direction: EOChar,
        data: Vec<u8>,
    },
    SendPacket {
        #[serde(rename = "playerId")]
        player_id: EOShort,
        action: EOChar,
        family: EOChar,
        direction: EOChar,
        data: Vec<u8>,
    },
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct WSCharacter {
    pub id: EOShort,
    pub name: String,
    pub x: EOChar,
    pub y: EOChar,
    pub direction: EOChar,
    #[serde(rename = "sitState")]
    pub sit_state: EOChar,
    pub hidden: bool,
    pub level: EOShort,
    pub gender: EOChar,
    pub skin: EOChar,
    pub hairstyle: EOChar,
    pub haircolor: EOChar,
    pub hp: EOThree,
    #[serde(rename = "maxHP")]
    pub max_hp: EOThree,
    pub mp: EOThree,
    #[serde(rename = "maxMP")]
    pub max_mp: EOThree,
    #[serde(rename = "guildTag")]
    pub guild_tag: String,
    pub boots: EOShort,
    pub armor: EOShort,
    pub hat: EOShort,
    pub weapon: EOShort,
    pub shield: EOShort,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct WSNPC {
    pub index: EOChar,
    pub id: EOShort,
    pub x: EOChar,
    pub y: EOChar,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct WSItem {
    pub index: EOShort,
    pub id: EOShort,
    pub power: EOChar,
    pub accuracy: EOChar,
    pub dexterity: EOChar,
    pub defense: EOChar,
    pub vitality: EOChar,
    pub aura: EOChar,
    pub amount: EOThree,
    pub x: EOChar,
    pub y: EOChar,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct WSGathering {
    pub index: EOChar,
    pub amount: EOChar,
}
