use ansi_term::Color;
use bytes::Bytes;
use eo::{
    data::EOInt,
    protocol::{CharacterMapInfo, Direction, Gender, NearbyInfo, SitState, Skin},
};

use crate::ws::{Message, WSCharacter, WSGathering, WSItem, WSNPC};

pub fn encrypt_string(str: &str, key: EOInt) -> String {
    let buf: Vec<u8> = str.as_bytes().to_vec();
    let mut result: Vec<u8> = Vec::with_capacity(str.len() * 2);

    for (i, &c) in buf.iter().enumerate() {
        let encrypted_value = ((c as i32 + (i + 1) as i32 * key as i32) % 256) as u8;
        result.push(0x41 + encrypted_value / 24);
        result.push(0x41 + encrypted_value % 24);
    }

    String::from_utf8_lossy(&result).to_string()
}

pub fn decrypt_string(encrypted_str: &str, key: EOInt) -> String {
    let buf: Vec<u8> = encrypted_str.as_bytes().to_vec();
    let mut result: Vec<u8> = Vec::with_capacity(encrypted_str.len() / 2);

    for i in 0..buf.len() / 2 {
        let c1 = buf[i * 2] as i32 - 0x41;
        let c2 = buf[i * 2 + 1] as i32 - 0x41;
        let decrypted_value = c1 * 24 + c2 - (i + 1) as i32 * key as i32;
        result.push(decrypted_value as u8);
    }

    for c in result.iter_mut() {
        *c += 0x1C;
    }

    String::from_utf8_lossy(&result).to_string()
}

const STRING_COLOR: Color = Color::White;
const DEFAULT_COLOR: Color = Color::Fixed(240);
const FF_COLOR: Color = Color::Fixed(160);
const FE_COLOR: Color = Color::Fixed(57);

pub fn pretty_print_packet(packet: &Bytes) {
    let mut string_bytes: Vec<u8> = Vec::new();
    for byte in packet.iter() {
        if byte.is_ascii_alphanumeric() || byte.is_ascii_punctuation() || *byte == 0x20 {
            string_bytes.push(*byte);
        } else {
            if string_bytes.len() > 5 {
                print!(
                    "{}",
                    STRING_COLOR.paint(&format!("\"{}\"", String::from_utf8_lossy(&string_bytes)))
                );
                print!(" ");
                string_bytes.clear();
            } else {
                for byte in &string_bytes {
                    match *byte {
                        0xFE => print!("{}", FE_COLOR.paint("FE")),
                        0xFF => print!("{}", FF_COLOR.paint("FF")),
                        _ => print!("{}", DEFAULT_COLOR.paint(&format!("{:X}", &byte))),
                    }
                    print!(" ");
                }
                string_bytes.clear();
            }
            match *byte {
                0xFE => print!("{}", FE_COLOR.paint("FE")),
                0xFF => print!("{}", FF_COLOR.paint("FF")),
                _ => print!("{}", DEFAULT_COLOR.paint(&format!("{:X}", &byte))),
            }
            print!(" ");
        }
    }

    if string_bytes.len() > 4 {
        print!(
            "{}",
            STRING_COLOR.paint(&format!("\"{}\"", String::from_utf8_lossy(&string_bytes)))
        );
        string_bytes.clear();
    } else if !string_bytes.is_empty() {
        for byte in &string_bytes {
            match *byte {
                0xFE => print!("{}", FE_COLOR.paint("FE")),
                0xFF => print!("{}", FF_COLOR.paint("FF")),
                _ => print!("{}", DEFAULT_COLOR.paint(&format!("{:X}", &byte))),
            }
            print!(" ");
        }
    }
    print!("\n\n");
}

pub fn character_map_info_to_ws(c: &CharacterMapInfo) -> WSCharacter {
    let mut direction = Direction::default();
    let mut sit_state = SitState::default();
    let mut hidden = false;
    let mut gender = Gender::default();
    let mut skin = Skin::default();

    {
        let mut value = c.direction_sitting_hidden;
        if value >= 40 {
            hidden = true;
            value -= 40;
        }

        if value >= 20 {
            sit_state = SitState::Chair;
            value -= 20;
        }

        if value >= 10 {
            sit_state = SitState::Floor;
            value -= 10;
        }

        direction = Direction::from_char(value).unwrap_or_default();
    }

    {
        let mut value = c.gender_skin;
        if value >= 124 {
            gender = Gender::Male;
            value -= 124;
        }

        skin = Skin::from_char(value).unwrap();
    }

    WSCharacter {
        id: c.id,
        name: c.name.to_owned(),
        x: c.coords.x,
        y: c.coords.y,
        direction: direction.to_char(),
        sit_state: sit_state.to_char(),
        hidden,
        level: c.level,
        gender: gender.to_char(),
        skin: skin.to_char(),
        hairstyle: c.hairstyle,
        haircolor: c.haircolor,
        hp: c.hp,
        max_hp: c.max_hp,
        mp: c.mp,
        max_mp: c.max_mp,
        guild_tag: c.guild_tag.to_owned(),
        boots: c.paperdoll.boots,
        armor: c.paperdoll.armor,
        hat: c.paperdoll.hat,
        weapon: c.paperdoll.weapon,
        shield: c.paperdoll.shield,
    }
}

pub fn nearby_to_ws_message(nearby: &NearbyInfo) -> Message {
    Message::SetNearbyInfo {
        characters: nearby
            .characters
            .iter()
            .map(|c| character_map_info_to_ws(c))
            .collect(),
        npcs: nearby
            .npcs
            .iter()
            .map(|n| WSNPC {
                index: n.index,
                id: n.id,
                x: n.coords.x,
                y: n.coords.y,
            })
            .collect(),
        items: nearby
            .items
            .iter()
            .map(|i| WSItem {
                index: i.index,
                id: i.id,
                power: i.power,
                accuracy: i.accuracy,
                dexterity: i.dexterity,
                defense: i.defense,
                vitality: i.vitality,
                aura: i.aura,
                amount: i.amount,
                x: i.coords.x,
                y: i.coords.y,
            })
            .collect(),
        gathering: nearby
            .resources
            .iter()
            .map(|r| WSGathering {
                index: r.index,
                amount: r.amount,
            })
            .collect(),
    }
}
