use serde::{Deserialize, Serialize};

use crate::{
    actor::Actor, audio::Audio, background::Background, portrait::Portrait, rich_text::RichText,
    text_box::TextBox,
};

/// The global state that's shared with Lua script
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Dialog {
    /// The next index of steps.
    pub next: usize,

    /// Pause for x milliseconds.
    pub pause: u64,
    /// End of paragraph. Pause until user inputs.
    pub eop: bool,

    /// The text box.
    pub text_box: TextBox,
    /// Milliseconds per character.
    pub mspc: u64,
    /// The chunk of text that need to be rendered now.
    pub chunk: RichText,

    /// If not none, show the choices and wait for user inputs.
    pub choices: Option<Vec<RichText>>,
    /// The index of chosen choice.
    pub chosen: Option<usize>,

    /// The portraits to be renders above the dialog box.
    pub portraits: Option<Vec<Portrait>>,

    /// The one who's speaking
    pub actor: Option<Actor>,

    /// The full screen background.
    pub background: Option<Background>,

    /// Background music
    pub bgm: Option<Audio>,
    /// Background sound effect
    pub bgs: Option<Audio>,
    /// Background voice acting
    pub bgv: Option<Audio>,
    /// Voice acting
    pub voice: Option<Audio>,
}
