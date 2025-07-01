use serde::{Deserialize, Serialize};

use crate::{font::Font, text_box::TextBox};

/// The default values that's shared with Lua script
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Defaults {
    pub mspc: u64,
    pub text_box: TextBox,
    pub chunk_font: Font,
    pub actor_name_font: Font,
    pub choice_font: Font,
}
