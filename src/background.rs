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
    Color([u8; 4]),
    Image {
        src: String,
        fit_mode: FitMode,
    },
    Animation {
        src: String,
        fit_mode: FitMode,
        play_mode: PlayMode,
    },
}

impl PartialEq for Background {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Color(lhs), Self::Color(rhs)) => lhs == rhs,
            (
                Self::Image {
                    src: lhs,
                    fit_mode: _,
                },
                Self::Image {
                    src: rhs,
                    fit_mode: _,
                },
            ) => lhs == rhs,
            (
                Self::Animation {
                    src: lhs,
                    fit_mode: _,
                    play_mode: _,
                },
                Self::Animation {
                    src: rhs,
                    fit_mode: _,
                    play_mode: _,
                },
            ) => lhs == rhs,
            _ => false,
        }
    }
}

impl Eq for Background {}
