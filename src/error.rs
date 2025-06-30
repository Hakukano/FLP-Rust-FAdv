#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Lua error: {0}")]
    Lua(#[from] mlua::Error),
}

pub type Result<T> = std::result::Result<T, Error>;
