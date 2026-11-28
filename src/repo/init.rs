use std::fs;
use std::path::Path;
use crate::error::VcoError;
use crate::repo::Repository;

pub fn init(path: &Path) -> Result<Repository, VcoError> {
    let vco_dir = path.join(".vco");

    if vco_dir.exists() {
        return Err(VcoError::User(".vco/ already exists".into()));
    }

    fs::create_dir_all(vco_dir.join("objects"))?;
    fs::create_dir_all(vco_dir.join("drafts"))?;

    fs::write(
        vco_dir.join("config.json"),
        r#"{"version":"0.1","repo_id":"","remotes":{}}"#,
    )?;
    fs::write(vco_dir.join("refs.json"), r#"{"branches":{},"HEAD":"main"}"#)?;
    fs::write(vco_dir.join("tracked.json"), r#"{"files":[]}"#)?;

    Ok(Repository {
        root: path.to_path_buf(),
    })
  } 
