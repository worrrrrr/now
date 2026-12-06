//! Canonical hashing for state and journal links.

use serde::Serialize;
use sha2::{Digest, Sha256};

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Hash a value through its canonical JSON form.
///
/// Only types owned by the kernel are hashed, so serialization cannot fail.
pub fn hash_json<T: Serialize>(value: &T) -> String {
    let bytes = serde_json::to_vec(value).expect("kernel state is serializable");
    sha256_hex(&bytes)
}
