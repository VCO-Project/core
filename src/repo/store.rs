use std::fs;
use std::path::Path;
use crate::error::VcoError;

pub fn write_object(root: &Path, hash: &str, json: &str) -> Result<(), VcoError> {
    let path = root.join(".vco/objects").join(format!("{hash}.json"));
    fs::write(path, json)?;
    Ok(())
}

pub fn read_object(root: &Path, hash: &str) -> Result<String, VcoError> {
    let path = root.join(".vco/objects").join(format!("{hash}.json"));
    fs::read_to_string(&path)
        .map_err(|e| VcoError::Repo(format!("object {hash} not found: {e}")))
} 
