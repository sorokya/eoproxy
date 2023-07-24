use bytes::Bytes;
use eo::{
    data::{decode_number, encode_number, Serializeable, StreamBuilder, StreamReader},
    protocol::{
        client, server, CharacterMapInfo, Coords, Direction, PacketAction, PacketFamily,
        PaperdollBahws, WarpAnimation, WarpType,
    },
};

use crate::player::PlayerHandle;

pub async fn private(player: PlayerHandle, data: Bytes) -> Bytes {
    let reader = StreamReader::new(data.clone());

    let mut private = client::chat::Private::default();
    private.deserialize(&reader);

    if &private.to_name == "!proxy" {
        let args: Vec<&str> = private.message.split(' ').collect();

        let response = match args[0] {
            "ping" => "pong".to_string(),
            "wb" => player.warp_back().await,
            "antiwarp" => player.toggle_anti_warp().await,
            "dlm" => {
              if let Ok(map_id) = u16::from_str_radix(args[1], 10) {
                player.request_map(map_id);
              }
              String::new()
            },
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
            "warp" => {
                if args.len() < 2 {
                    "Please enter a map id".to_string()
                } else {
                    if let Ok(map_id) = u16::from_str_radix(args[1], 10) {
                        let coords: Result<Vec<u8>, _> = args
                            .iter()
                            .skip(2)
                            .take(2)
                            .map(|arg| u8::from_str_radix(arg, 10))
                            .collect();

                        let coords = match coords {
                            Ok(coords) => Coords {
                                x: coords[0],
                                y: coords[1],
                            },
                            Err(err) => Coords::default(),
                        };

                        player.fake_warp(map_id, coords).await;
                        format!(
                            "Warping to map {}! Remember to use the return command to come back!",
                            map_id
                        )
                    } else {
                        format!("Invalid map id: {}", args[1])
                    }
                }
            }
            "return" => {
                player.return_from_fake_warp().await;
                "Welcome back!".to_string()
            }
            _ => format!("Unrecognized command: {}", args[0]),
        };

        if response.len() > 0 {
            let private = server::chat::Private {
                from_name: "!proxy".to_string(),
                message: response,
            };

            let mut builder = StreamBuilder::new();
            private.serialize(&mut builder);

            player.send_to_client(PacketAction::Private, PacketFamily::Chat, builder.get());
        }

        return Bytes::new();
    }

    data
}
