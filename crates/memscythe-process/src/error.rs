use crate::Pid;
use std::fmt;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("process {0:?} does not exist")]
    ProcessNotFound(Pid),

    #[error("permission denied while accessing process {0:?}")]
    PermissionDenied(Pid),

    #[error("failed to parse /proc maps line: {0}")]
    InvalidMapsLine(String),

    #[error("invalid address range: {start:#x}..{end:#x}")]
    InvalidAddressRange { start: usize, end: usize },

    #[error(transparent)]
    Io(#[from] std::io::Error),

    #[error("failed to parse region permissions: {0}")]
    ParseRegionPermissions(ParseRegionPermissionsError),

    #[cfg(target_os = "windows")]
    #[error(transparent)]
    Windows(#[from] windows::core::Error),

    #[cfg(target_os = "windows")]
    #[error(
        "partial read from process {pid:?} at address {address:#x}: read {read} of {requested} bytes"
    )]
    PartialRead {
        pid: Pid,
        address: usize,
        read: usize,
        requested: usize,
    },

    #[cfg(target_os = "windows")]
    #[error(
        "partial write from process {pid:?} at address {address:#x}: read {written} of {requested} bytes"
    )]
    PartialWrite {
        pid: Pid,
        address: usize,
        written: usize,
        requested: usize,
    },
}

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseRegionPermissionsError {
    InvalidLength { actual: usize },
    InvalidReadable(char),
    InvalidWritable(char),
    InvalidExecutable(char),
    InvalidSharing(char),
}

impl fmt::Display for ParseRegionPermissionsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidLength { actual } => {
                write!(f, "expected permission string of length 4, got {actual}")
            }
            Self::InvalidReadable(ch) => {
                write!(f, "invalid readable permission character: {ch:?}")
            }
            Self::InvalidWritable(ch) => {
                write!(f, "invalid writable permission character: {ch:?}")
            }
            Self::InvalidExecutable(ch) => {
                write!(f, "invalid executable permission character: {ch:?}")
            }
            Self::InvalidSharing(ch) => {
                write!(f, "invalid sharing permission character: {ch:?}")
            }
        }
    }
}

impl From<ParseRegionPermissionsError> for Error {
    fn from(err: ParseRegionPermissionsError) -> Self {
        Self::ParseRegionPermissions(err)
    }
}

impl std::error::Error for ParseRegionPermissionsError {}
