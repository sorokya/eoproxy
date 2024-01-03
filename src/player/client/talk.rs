use bytes::Bytes;
use eo::{
    data::{decode_number, encode_number, Serializeable, StreamBuilder, StreamReader},
    protocol::{client, server, PacketAction, PacketFamily},
};

use crate::player::PlayerHandle;

pub async fn tell(player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    let mut private = client::talk::Tell::default();
    private.deserialize(&reader);

    if &private.name == "!proxy" {
        let args: Vec<&str> = private.message.split(' ').collect();

        let response = match args[0] {
            "cp" => {
                let buf: Result<Vec<u8>, _> = args
                    .iter()
                    .skip(1)
                    .map(|arg| u8::from_str_radix(arg, 16))
                    .collect();

                if buf.is_err() {
                    String::from("Invalid hex")
                } else {
                    let buf = buf.unwrap();
                    if buf.len() < 3 {
                        String::from("Not enough arguments")
                    } else {
                        let mut builder = StreamBuilder::new();
                        for byte in &buf {
                            builder.add_byte(*byte);
                        }
                        player.send_to_server(
                            PacketAction::from_byte(buf[0]).unwrap(),
                            PacketFamily::from_byte(buf[1]).unwrap(),
                            builder.get(),
                        );

                        String::new()
                    }
                }
            }
            "sp" => {
                let buf: Result<Vec<u8>, _> = args
                    .iter()
                    .skip(1)
                    .map(|arg| u8::from_str_radix(arg, 16))
                    .collect();

                if buf.is_err() {
                    String::from("Invalid hex")
                } else {
                    let buf = buf.unwrap();
                    if buf.len() < 3 {
                        String::from("Not enough arguments")
                    } else {
                        let mut builder = StreamBuilder::new();
                        for byte in &buf {
                            builder.add_byte(*byte);
                        }
                        player.send_to_client(
                            PacketAction::from_byte(buf[0]).unwrap(),
                            PacketFamily::from_byte(buf[1]).unwrap(),
                            builder.get(),
                        );

                        String::new()
                    }
                }
            }
            "ping" => "pong".to_string(),
            "wb" => player.warp_back().await,
            "antiwarp" => player.toggle_anti_warp().await,
            "quake" => {
                let strength = if args.len() < 2 {
                    1
                } else {
                    u8::from_str_radix(args[1], 10).unwrap_or(1)
                };

                let mut builder = StreamBuilder::new();
                builder.add_char(1);
                builder.add_char(strength);

                player.send_to_client(PacketAction::Use, PacketFamily::Effect, builder.get());

                String::new()
            }
            "decode" => {
                if args.len() > 5 {
                    "Too many arguments".to_string()
                } else {
                    // Convert the hex arguments into u8 vec
                    let buf: Result<Vec<u8>, _> = args
                        .iter()
                        .skip(1)
                        .map(|arg| u8::from_str_radix(arg, 16))
                        .collect();

                    match buf {
                        Ok(buf) => format!("{}", decode_number(&buf[..])),
                        Err(err) => format!("Error decoding hex: {}", err),
                    }
                }
            }
            "encode" => {
                if args.len() < 2 {
                    "Please enter a number to encode".to_string()
                } else {
                    if let Ok(number) = u32::from_str_radix(args[1], 10) {
                        format!("{:X?}", encode_number(number))
                    } else {
                        format!("Invalid number: {}", args[1])
                    }
                }
            }
            _ => format!("Unrecognized command: {}", args[0]),
        };

        if response.len() > 0 {
            let private = server::talk::Tell {
                player_name: "!proxy".to_string(),
                message: response,
            };

            let mut builder = StreamBuilder::new();
            private.serialize(&mut builder);

            player.send_to_client(PacketAction::Tell, PacketFamily::Talk, builder.get());
        }

        return Bytes::new();
    }

    data
}
