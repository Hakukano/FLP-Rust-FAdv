use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
pub enum FontStyle {
    Normal,
    Italic,
    Oblique,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Font {
    /// Font's source, could be a file path, a name etc.
    pub src: String,
    pub size: f32,
    pub style: FontStyle,
    pub weight: u16,
    /// R, G, B, A
    pub color: (u8, u8, u8, u8),
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Actor {
    /// Actor's name
    pub name: String,
    pub name_font: Font,
    /// Actor's avatar or icon. Hidden if None
    pub avatar: Option<String>,
}

/// The global state that's shared with Lua script
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct State {
    /// The current index of steps. Usually you don't want to manually set this value
    pub index: usize,
    /// The one who's speaking
    pub actor: Actor,
}
