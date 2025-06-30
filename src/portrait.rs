use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Portrait {
    pub image: String,
    pub offset_x: f32,
    pub offset_y: f32,
    pub focused: bool,
}
