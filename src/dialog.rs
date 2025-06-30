use serde::{Deserialize, Serialize};

use crate::{actor::Actor, background::Background, portrait::Portrait, rich_text::RichText};

/// The global state that's shared with Lua script
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Dialog {
    /// The next index of steps.
    pub next: usize,
    /// End of paragraph.
    pub eop: bool,
    /// The chunk of text that need to be rendered now.
    pub chunk: RichText,
    /// The full screen background.
    pub background: Option<Background>,
    /// The portraits to be renders above the dialog box.
    pub portraits: Vec<Portrait>,
    /// The one who's speaking
    pub actor: Option<Actor>,
    /// If not none, show the choices and wait for user inputs.
    pub choices: Option<Vec<RichText>>,
    /// The index of chosen choice.
    pub chosen: Option<usize>,
}
