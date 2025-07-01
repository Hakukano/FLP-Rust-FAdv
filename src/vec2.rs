use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}
