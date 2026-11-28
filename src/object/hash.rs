use sha2::{Digest, Sha256};
use crate::error::VcoError;

/// Вычисляет SHA-256 от канонической формы JSON (RFC 8785).
/// Возвращает lowercase hex-строку.
pub fn canonical_hash<T: serde::Serialize>(value: &T) -> Result<String, VcoError> {
    let canonical = serde_jcs::to_vec(value)
        .map_err(|e| VcoError::Repo(format!("canonicalization failed: {e}")))?;
    let mut hasher = Sha256::new();
    hasher.update(&canonical);
    let digest = hasher.finalize();
    Ok(format!("{:x}", digest))
}
