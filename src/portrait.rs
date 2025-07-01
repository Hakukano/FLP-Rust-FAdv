use serde::{Deserialize, Serialize};

use crate::vec2::Vec2;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Portrait {
    pub image: String,
    pub position: Vec2,
    pub focused: bool,
}
