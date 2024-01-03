use ansi_term::Color;
use bytes::Bytes;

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
