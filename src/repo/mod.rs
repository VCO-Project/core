pub mod init;
pub mod refs;
pub mod store;

use std::path::{Path, PathBuf};
use crate::error::VcoError;

pub struct Repository {
    pub root: PathBuf,
}

impl Repository {
    /// Ищет `.vco/` вверх по дереву от `path`, как git.
    pub fn discover(path: &Path) -> Result<Self, VcoError> {
        let mut current = path
            .canonicalize()
            .map_err(|e| VcoError::Repo(format!("cannot resolve path: {e}")))?;

        loop {
            if current.join(".vco").is_dir() {
                return Ok(Self { root: current });
            }
            if !current.pop() {
                return Err(VcoError::Repo(
                    "not a VCO repository (no .vco/ found)".into(),
                ));
            }
        }
    }
}
