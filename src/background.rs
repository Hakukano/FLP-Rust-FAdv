use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub enum FitMode {
    FillWidth,
    FillHeight,
    Stretch,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub enum PlayMode {
    Once,
    Loop,
    Pendulum,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub enum Background {
    MonoColor([u8; 4]),
    StaticImage {
        src: String,
        fit_mode: FitMode,
    },
    Animation {
        src: String,
        fit_mode: FitMode,
        play_mode: PlayMode,
    },
}
