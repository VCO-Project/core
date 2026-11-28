use std::fs;
use std::path::Path;
use crate::error::VcoError;

pub fn read_json(path: &Path) -> Result<serde_json::Value, VcoError> {
    let content = fs::read_to_string(path)?;
    Ok(serde_json::from_str(&content)?)
}

pub fn write_json(path: &Path, value: &serde_json::Value) -> Result<(), VcoError> {
    let content = serde_json::to_string_pretty(value)?;
    fs::write(path, content)?;
    Ok(())
}

pub fn read_tracked(root: &Path) -> Result<Vec<String>, VcoError> {
    let path = root.join(".vco/tracked.json");
    let value = read_json(&path)?;

    let files = value["files"]
        .as_array()
        .ok_or_else(|| VcoError::Repo("tracked.json: missing 'files' array".into()))?
        .iter()
        .map(|v| v.as_str().unwrap_or("").to_string())
        .collect();

    Ok(files)
}

pub fn write_tracked(root: &Path, files: &[String]) -> Result<(), VcoError> {
    let path = root.join(".vco/tracked.json");
    let value = serde_json::json!({ "files": files });
    write_json(&path, &value)
}

pub fn read_head_branch(root: &Path) -> Result<String, VcoError> {
    let path = root.join(".vco/refs.json");
    let value = read_json(&path)?;

    value["HEAD"]
        .as_str()
        .map(|s| s.to_string())
        .ok_or_else(|| VcoError::Repo("refs.json: missing HEAD".into()))
}

pub fn read_branch_hash(root: &Path, branch: &str) -> Result<Option<String>, VcoError> {
    let path = root.join(".vco/refs.json");
    let value = read_json(&path)?;

    Ok(value["branches"][branch].as_str().map(|s| s.to_string()))
}

pub fn write_branch_hash(root: &Path, branch: &str, hash: &str) -> Result<(), VcoError> {
    let path = root.join(".vco/refs.json");
    let mut value = read_json(&path)?;

    value["branches"][branch] = serde_json::Value::String(hash.to_string());
    write_json(&path, &value)
}
