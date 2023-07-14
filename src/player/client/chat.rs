use bytes::Bytes;
use eo::{
    data::{decode_number, Serializeable, StreamBuilder, StreamReader},
    protocol::{client, server, PacketAction, PacketFamily},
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
