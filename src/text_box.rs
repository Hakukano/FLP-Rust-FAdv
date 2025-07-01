use serde::{Deserialize, Serialize};

use crate::{background::Background, frame::Frame, vec2::Vec2};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TextBox {
    pub position: Vec2,
    pub size: Vec2,
    pub frame: Frame,
    pub background: Background,
}
