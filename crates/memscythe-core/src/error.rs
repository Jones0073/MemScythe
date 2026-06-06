#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid byte length: expected at least {expected}, got {actual}")]
    InvalidByteLength { expected: usize, actual: usize },
}

pub type Result<T> = std::result::Result<T, Error>;
