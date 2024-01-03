use bytes::Bytes;
use chrono::Utc;
use eo::{
    data::{Serializeable, StreamReader},
    protocol::{server::effect::Use, MapEffect},
};
use tokio::{fs, io::AsyncWriteExt};

use crate::player::PlayerHandle;

pub async fn r#use(player: PlayerHandle, data: Bytes) -> Bytes {
    return data;
    let reader = StreamReader::new(data.clone());

    let mut packet = Use::default();
    packet.deserialize(&reader);

    if packet.effect == MapEffect::Quake {
        let now = Utc::now();
        let previous_timestamp = player.get_timestamp().await;

        // Log to TSV file
        let mut file = fs::OpenOptions::new()
            .write(true)
            .append(true)
            .create(true)
            .open("quake_data.txt")
            .await
            .unwrap();

        // Append header if file is empty
        if file.metadata().await.unwrap().len() == 0 {
            file.write(b"magnitude\ttimestamp\tdiff").await.unwrap();
        }

        let diff = match previous_timestamp {
            Some(timestamp) => now.timestamp_millis() - timestamp.timestamp_millis(),
            None => 0,
        };

        file.write(
            format!(
                "\n{}\t{}\t{}",
                packet.param,
                now.format("%Y-%m-%d %H:%M:%S.%3f"),
                diff
            )
            .as_bytes(),
        )
        .await
        .unwrap();

        player.set_timestamp(now);
    }

    data
}

pub async fn report(player: PlayerHandle, data: Bytes) -> Bytes {
    return data;
    let now = Utc::now();
    let previous_timestamp = player.get_timestamp().await;

    let diff = match previous_timestamp {
        Some(timestamp) => now.timestamp_millis() - timestamp.timestamp_millis(),
        None => 0,
    };

    debug!("Spikes diff: {} ({} ticks)", diff, diff / 125);

    player.set_timestamp(now);

    data
}

pub async fn spec(player: PlayerHandle, data: Bytes) -> Bytes {
    let now = Utc::now();
    let previous_timestamp = player.get_timestamp().await;

    let diff = match previous_timestamp {
        Some(timestamp) => now.timestamp_millis() - timestamp.timestamp_millis(),
        None => 0,
    };

    debug!("Drain diff: {} ({} ticks)", diff, diff / 125);

    player.set_timestamp(now);

    data
}
