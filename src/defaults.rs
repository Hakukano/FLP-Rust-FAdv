use serde::{Deserialize, Serialize};

use crate::font::Font;

/// The default values that's shared with Lua script
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Defaults {
    pub chunk_font: Font,
    pub actor_name_font: Font,
    pub choice_font: Font,
}
