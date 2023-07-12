const VERSION: &str = "0.0.0";

#[macro_use]
extern crate log;

#[macro_use]
extern crate serde_derive;

use std::{cell::RefCell, collections::VecDeque};

use bytes::Bytes;

use eo::{
    data::{EOByte, EOInt, EOShort, Serializeable, StreamBuilder, StreamReader},
    net::ClientSequencer,
    protocol::{
        client,
        server::{self, init::InitData},
        PacketAction, PacketFamily,
    },
};
use lazy_static::lazy_static;

pub type PacketBuf = Vec<EOByte>;

mod character;
mod player;
mod settings;
use settings::Settings;
use tokio::{
    net::{TcpListener, TcpStream},
    signal,
};

mod bus;
use bus::Bus;

lazy_static! {
    static ref SETTINGS: Settings = Settings::new().expect("Failed to load settings!");
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(feature = "console")]
    console_subscriber::init();

    if std::env::var("RUST_LOG").is_err() {
        std::env::set_var("RUST_LOG", "info");
    }
    pretty_env_logger::init();
    println!(
        "'||''''|   ..|''||   '||''|.
||  .    .|'    ||   ||   || ... ..    ...   ... ... .... ...
||''|    ||      ||  ||...|'  ||' '' .|  '|.  '|..'   '|.  |
||       '|.     ||  ||       ||     ||   ||   .|.     '|.|
.||.....|  ''|...|'  .||.     .||.     '|..|' .|  ||.    '|
                                                       .. |
                                                        ''      \nThe rusty endless online proxy: v{}\n",
        VERSION
    );

    let tcp_listener =
        TcpListener::bind(format!("{}:{}", SETTINGS.proxy.host, SETTINGS.proxy.port))
            .await
            .unwrap();

    info!(
        "listening at {}:{}",
        SETTINGS.proxy.host, SETTINGS.proxy.port
    );

    tokio::spawn(async move {
        loop {
            let (client_socket, addr) = tcp_listener.accept().await.unwrap();
            info!("connection accepted ({})", addr);

            tokio::spawn(async move {
                let server_socket = TcpStream::connect(format!(
                    "{}:{}",
                    SETTINGS.server.host, SETTINGS.server.port
                ))
                .await
                .unwrap();

                let mut client_bus = Bus::new(client_socket, "Client".to_string());
                let mut sequencer = ClientSequencer::default();
                let mut extra_param: EOInt = 0;
                let mut server_bus = Bus::new(server_socket, "Server".to_string());
                let mut client_queue: RefCell<VecDeque<Bytes>> = RefCell::new(VecDeque::new());
                let mut server_queue: RefCell<VecDeque<Bytes>> = RefCell::new(VecDeque::new());

                loop {
                    tokio::select! {
                        result = client_bus.recv() => match result {
                            Some(Ok(packet)) => {
                                client_queue.get_mut().push_back(packet);
                            },
                            Some(Err(e)) => {
                                match e.kind() {
                                    std::io::ErrorKind::BrokenPipe => {
                                        info!("Client Closed by peer");
                                        break;
                                    },
                                    _ => {
                                        error!("Unknown error");
                                        break;
                                    }
                                }
                            },
                            None => {
                            }
                        },
                        result = server_bus.recv() => match result {
                            Some(Ok(packet)) => {
                                server_queue.get_mut().push_back(packet);
                            },
                            Some(Err(e)) => {
                                match e.kind() {
                                    std::io::ErrorKind::BrokenPipe => {
                                        info!("Server Closed by peer");
                                        break;
                                    },
                                    _ => {
                                        error!("Unknown error");
                                        break;
                                    }
                                }
                            },
                            None => {
                            }
                        },
                    }

                    if let Some(packet) = client_queue.get_mut().pop_front() {
                        let string = String::from_utf8_lossy(&packet);

                        let reader = StreamReader::new(packet.clone());
                        reader.seek(2);

                        let action = packet[0];
                        let family = packet[1];

                        let action_str = match PacketAction::from_byte(action) {
                            Some(action) => format!("{:?}", action),
                            None => format!("{}", action),
                        };

                        let family_str = match PacketFamily::from_byte(family) {
                            Some(family) => format!("{:?}", family),
                            None => format!("{}", family),
                        };

                        debug!(
                            "C->S ({}_{}): {:X?}\n{}",
                            family_str,
                            action_str,
                            &packet[..],
                            string
                        );

                        let mut new_encryption: Option<EOShort> = None;
                        if action == PacketAction::Init.to_byte()
                            && family == PacketFamily::Init.to_byte()
                        {
                            let mut init_request = client::init::Init::default();
                            init_request.deserialize(&reader);
                            info!("Client init request: {:#?}", init_request);
                            server_bus
                                .packet_processor
                                .set_challenge(init_request.challenge);
                            client_bus
                                .packet_processor
                                .set_challenge(init_request.challenge);
                            extra_param = init_request.challenge % 252;
                        } else {
                            reader.seek(1); // skip sequence
                        }

                        if action == PacketAction::Confirm.to_byte()
                            && family == PacketFamily::Security.to_byte()
                        {
                            let mut reply = client::security::Confirm::default();
                            reply.deserialize(&reader);
                            info!("Client security confirm: {:#?}", reply);
                        }

                        if action == PacketAction::Request.to_byte()
                            && family == PacketFamily::Play.to_byte()
                        {
                            reader.get_int(); // player_id
                            new_encryption = Some(reader.get_char() as EOShort);
                        }

                        if action == PacketAction::Request.to_byte()
                            && family == PacketFamily::Login.to_byte()
                        {
                            let mut request = client::login::Request::default();
                            request.deserialize(&reader);
                            info!("Login request: {:#?}", request);

                            info!(
                                "Password decrypted with key {}: {}",
                                extra_param + 124,
                                decrypt_string(&request.password, extra_param + 124)
                            );
                        }

                        reader.reset();
                        reader.seek(2);

                        let mut builder = StreamBuilder::new();
                        if action != PacketAction::Init.to_byte()
                            && family != PacketFamily::Init.to_byte()
                        {
                            let sequence_bytes = sequencer.get_sequence_bytes();
                            builder.add_byte(sequence_bytes[0]);
                            reader.seek(1); // skip sequence
                        }
                        builder.append(reader.get_vec(reader.remaining()));
                        server_bus
                            .send(action, family, builder.get())
                            .await
                            .unwrap();

                        if let Some(new_encryption) = new_encryption {
                            client_bus
                                .packet_processor
                                .update_encryption_from_client(new_encryption);
                            server_bus
                                .packet_processor
                                .update_encryption_from_client(new_encryption);
                        }
                    }

                    if let Some(packet) = server_queue.get_mut().pop_front() {
                        let string = String::from_utf8_lossy(&packet);
                        let action = packet[0];
                        let family = packet[1];

                        let action_str = match PacketAction::from_byte(action) {
                            Some(action) => format!("{:?}", action),
                            None => format!("{}", action),
                        };

                        let family_str = match PacketFamily::from_byte(family) {
                            Some(family) => format!("{:?}", family),
                            None => format!("{}", family),
                        };

                        debug!(
                            "S->C ({}_{}): {:X?}\n{}",
                            family_str,
                            action_str,
                            &packet[..],
                            string
                        );

                        let reader = StreamReader::new(packet.clone());
                        reader.seek(2);

                        let mut new_encryption: Option<EOShort> = None;

                        if action == PacketAction::Init.to_byte()
                            && family == PacketFamily::Init.to_byte()
                        {
                            let mut init_response = server::init::Init::default();
                            init_response.deserialize(&reader);
                            info!("Server init response: {:#?}", init_response);

                            if let InitData::Ok(data) = init_response.data {
                                server_bus.packet_processor.set_keys_from_init(
                                    data.server_encryption_key,
                                    data.client_encryption_key,
                                );
                                client_bus.packet_processor.set_keys_from_init(
                                    data.server_encryption_key,
                                    data.client_encryption_key,
                                );
                                sequencer.set_init_sequence(
                                    data.seq_bytes[0] as EOInt,
                                    data.seq_bytes[1] as EOInt,
                                );
                                extra_param += data.unk1 as EOInt;
                            }
                        }

                        if action == PacketAction::Confirm.to_byte()
                            && family == PacketFamily::Play.to_byte()
                        {
                            new_encryption = Some(reader.get_char() as EOShort);
                        }

                        if action == PacketAction::Set.to_byte()
                            && family == PacketFamily::Security.to_byte()
                        {
                            let mut set = server::security::Set::default();
                            set.deserialize(&reader);
                            sequencer.set_new_initial_sequence_number(
                                set.seq1 as EOInt,
                                set.seq2 as EOInt,
                            );
                        }

                        let mut builder = StreamBuilder::new();
                        reader.reset();
                        reader.seek(2);
                        builder.append(reader.get_vec(reader.remaining()));
                        client_bus
                            .send(action, family, builder.get())
                            .await
                            .unwrap();

                        if let Some(new_encryption) = new_encryption {
                            client_bus
                                .packet_processor
                                .update_encryption_from_server(new_encryption);
                            server_bus
                                .packet_processor
                                .update_encryption_from_server(new_encryption);
                        }
                    }
                }
            });
        }
    });

    match signal::ctrl_c().await {
        Ok(()) => {}

        Err(err) => {
            eprintln!("Unable to listen for shutdown signal: {}", err);
        }
    }

    Ok(())
}

fn encrypt_string(str: &str, key: EOInt) -> String {
    let buf: Vec<u8> = str.as_bytes().to_vec();
    let mut result: Vec<u8> = Vec::with_capacity(str.len() * 2);

    for (i, &c) in buf.iter().enumerate() {
        let encrypted_value = ((c as i32 + (i + 1) as i32 * key as i32) % 256) as u8;
        result.push(0x41 + encrypted_value / 24);
        result.push(0x41 + encrypted_value % 24);
    }

    String::from_utf8_lossy(&result).to_string()
}

fn decrypt_string(encrypted_str: &str, key: EOInt) -> String {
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
