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
    pub color: [u8; 4],
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RichText {
    pub text: String,
    /// If None, use default font
    pub font: Option<Font>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Actor {
    /// Actor's name
    pub name: RichText,
    /// Actor's avatar or icon. Hidden if None
    pub avatar: Option<String>,
}

/// The global state that's shared with Lua script
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct State {
    /// The next index of steps. Should set this to 0 initially
    pub next: usize,
    /// End of paragraph. Should set this to true initially.
    pub eop: bool,
    /// The chunk of text that need to be rendered now.
    pub chunk: RichText,
    /// If not none, show the choices and wait for user inputs.
    pub choices: Option<Vec<RichText>>,
    /// The index of chosen choice.
    pub chosen: Option<usize>,
    /// The one who's speaking
    pub actor: Actor,
}
