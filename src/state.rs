use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize)]
pub struct State {
    pub index: usize,
    pub total: usize,
}
