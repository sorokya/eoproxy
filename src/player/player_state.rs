#[derive(Debug, PartialEq, Eq)]
pub enum PlayerState {
    Uninitialized,
    Initialized,
    LoggedIn,
    Playing,
}

impl Default for PlayerState {
    fn default() -> Self {
        Self::Uninitialized
    }
}
