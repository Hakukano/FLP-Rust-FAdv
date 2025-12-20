use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub enum PlayMode {
    Once,
    Loop,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Audio {
    pub src: String,
    pub play_mode: PlayMode,
    /// volume * volume_modifier / 100
    pub volume_modifier: u16,
}

impl PartialEq for Audio {
    fn eq(&self, other: &Self) -> bool {
        self.src == other.src
    }
}

impl Eq for Audio {}
