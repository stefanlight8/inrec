use std::io;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum FormatError {
    #[error("invalid magic")]
    InvalidMagic,
    #[error("invalid version: {0}")]
    InvalidVersion(u16),
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Postcard(#[from] postcard::Error),
}
