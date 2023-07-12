use bytes::{BufMut, Bytes, BytesMut};
use chrono::{DateTime, Local};
use eo::{
    data::{encode_number, EOByte},
    net::{PacketProcessor, PacketSource},
    protocol::{PacketAction, PacketFamily},
};
use tokio::net::TcpStream;

const PACKET_HEADER_SIZE: usize = 2;
const PACKET_LENGTH_SIZE: usize = 2;

#[derive(Debug)]
pub struct Bus {
    socket: TcpStream,
    pub packet_processor: PacketProcessor,
    timestamp: DateTime<Local>,
    name: String,
    packet_length: usize,
    amount_read: usize,
    buf: Option<Vec<u8>>,
}

impl Bus {
    pub fn new(socket: TcpStream, name: String) -> Self {
        Self {
            socket,
            packet_processor: PacketProcessor::default(),
            timestamp: Local::now(),
            name,
            packet_length: 0,
            amount_read: 0,
            buf: None,
        }
    }

    pub async fn send_raw(&mut self, mut data: Bytes) -> std::io::Result<()> {
        let packet_size = data.len();

        self.timestamp = Local::now();
        trace!(
            "{} Send: [{}] {:?}",
            self.name,
            self.timestamp.format("%M:%S.%f"),
            &data[..]
        );

        let length_bytes = encode_number(packet_size as u32);
        let mut buf = BytesMut::with_capacity(2 + packet_size);
        buf.put_slice(length_bytes[0..2].as_ref());
        buf.put(data);

        match self.socket.try_write(&buf) {
            Ok(num_of_bytes_written) => {
                if num_of_bytes_written != packet_size + PACKET_LENGTH_SIZE {
                    error!(
                        "Written bytes ({}) doesn't match packet size ({})",
                        num_of_bytes_written, packet_size
                    );
                }
            }
            _ => {
                error!("Error writing to socket");
            }
        }

        Ok(())
    }

    pub async fn send(
        &mut self,
        action: EOByte,
        family: EOByte,
        data: Bytes,
    ) -> std::io::Result<()> {
        let packet_size = 2 + data.len();
        let length_bytes = encode_number(packet_size as u32);

        let mut buf = BytesMut::with_capacity(2 + packet_size);
        buf.put_slice(length_bytes[0..2].as_ref());
        buf.put_u8(action);
        buf.put_u8(family);
        buf.put(data);

        self.timestamp = Local::now();
        trace!(
            "{} Send: [{}] {:?}",
            self.name,
            self.timestamp.format("%M:%S.%f"),
            &buf[..]
        );

        let mut data_buf = buf.split_off(2);
        if data_buf[0] != 0xFF && data_buf[1] != 0xFF {
            self.packet_processor.encode(
                match self.name.as_str() {
                    "Server" => PacketSource::Client,
                    _ => PacketSource::Server,
                },
                &mut data_buf,
            );
        }
        buf.unsplit(data_buf);

        trace!(
            "{} Send Raw: [{}] {:?}",
            self.name,
            self.timestamp.format("%M:%S.%f"),
            &buf[..]
        );

        match self.socket.try_write(&buf) {
            Ok(num_of_bytes_written) => {
                if num_of_bytes_written != packet_size + PACKET_LENGTH_SIZE {
                    error!(
                        "Written bytes ({}) doesn't match packet size ({})",
                        num_of_bytes_written, packet_size
                    );
                }
            }
            _ => {
                error!("Error writing to socket");
            }
        }

        Ok(())
    }

    pub async fn recv(&mut self) -> Option<std::io::Result<Bytes>> {
        match self.get_packet_length().await {
            Some(Ok(packet_length)) => {
                if packet_length > 0 {
                    self.packet_length = packet_length;
                    match self.read(packet_length).await {
                        Some(Ok(_)) => {
                            let mut data_buf = self.buf.as_ref().unwrap().clone();

                            trace!(
                                "{} Receive Raw: [{}] {:?}",
                                self.name,
                                self.timestamp.format("%M:%S.%f"),
                                &data_buf[..]
                            );

                            self.packet_processor.decode(
                                match self.name.as_str() {
                                    "Server" => PacketSource::Server,
                                    _ => PacketSource::Client,
                                },
                                &mut data_buf,
                            );

                            self.timestamp = Local::now();
                            trace!(
                                "{} Receive: [{}] {:?}",
                                self.name,
                                self.timestamp.format("%M:%S.%f"),
                                &data_buf[..]
                            );
                            self.buf = None;
                            let data_buf = Bytes::from(data_buf);
                            Some(Ok(data_buf))
                        }
                        Some(Err(e)) => Some(Err(e)),
                        None => None,
                    }
                } else {
                    None
                }
            }
            Some(Err(e)) => Some(Err(e)),
            None => None,
        }
    }

    async fn get_packet_length(&mut self) -> Option<std::io::Result<usize>> {
        if self.packet_length > 0 {
            return Some(Ok(self.packet_length));
        }

        match self.read(2).await {
            Some(Ok(_)) => {
                let buf = self.buf.as_ref().unwrap().clone();
                self.buf = None;
                Some(Ok(eo::data::decode_number(&buf) as usize))
            }
            Some(Err(e)) => Some(Err(e)),
            None => None,
        }
    }

    async fn read(&mut self, length: usize) -> Option<std::io::Result<()>> {
        if self.buf.is_none() {
            self.buf = Some(vec![0; length]);
        }

        self.socket.readable().await.unwrap();
        if let Some(buf) = self.buf.as_mut() {
            let mut recv_buf = vec![0; length - self.amount_read];

            match self.socket.try_read(&mut recv_buf) {
                Ok(0) => {
                    return Some(Err(std::io::Error::new(
                        std::io::ErrorKind::BrokenPipe,
                        "Connection closed",
                    )));
                }
                Ok(bytes_read) => {
                    buf.splice(self.amount_read..self.amount_read + bytes_read, recv_buf);

                    self.amount_read += bytes_read;

                    if self.amount_read == length {
                        self.amount_read = 0;
                        self.packet_length = 0;
                        return Some(Ok(()));
                    }
                }
                Err(_) => {
                    return None;
                }
            }
        }

        None
    }
}
