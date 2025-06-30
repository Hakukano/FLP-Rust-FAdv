use serde::{Deserialize, Serialize};

use crate::rich_text::RichText;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Actor {
    /// Actor's name
    pub name: RichText,
    /// Actor's avatar or icon. Hidden if None
    pub avatar: Option<String>,
}
