use serde::{Deserialize, Serialize};

use crate::font::Font;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RichText {
    pub text: String,
    pub font: Font,
}
