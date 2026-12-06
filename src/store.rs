//! Journal persistence. A host adapter; the kernel never touches files.

use std::fmt;
use std::fs;
use std::path::Path;

use crate::journal::{Journal, JournalError};

pub fn save(journal: &Journal, path: &Path) -> Result<(), StoreError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(StoreError::Io)?;
    }
    fs::write(path, journal.render()).map_err(StoreError::Io)
}

pub fn load(path: &Path) -> Result<Journal, StoreError> {
    let text = fs::read_to_string(path).map_err(StoreError::Io)?;
    Journal::parse(&text).map_err(StoreError::Journal)
}

#[derive(Debug)]
pub enum StoreError {
    Io(std::io::Error),
    Journal(JournalError),
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::Io(error) => write!(f, "journal io: {error}"),
            StoreError::Journal(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for StoreError {}
