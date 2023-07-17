use ansi_term::Color;
use bytes::Bytes;
use eo::data::EOInt;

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
