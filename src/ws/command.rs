use super::message::Message;

#[derive(Debug)]
pub enum Command {
    SendMessage(Message),
}
