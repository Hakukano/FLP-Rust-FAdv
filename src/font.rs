use serde::{Deserialize, Serialize};

use crate::font_style::FontStyle;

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
