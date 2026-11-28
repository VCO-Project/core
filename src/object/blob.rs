use serde::{Deserialize, Serialize};
use crate::error::VcoError;
use crate::object::hash::canonical_hash;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Blob {
    #[serde(rename = "type")]
    pub kind: String,
    pub encoding: String,
    pub content: String,
}

impl Blob {
    pub fn new_text(content: String) -> Self {
        Self {
            kind: "blob".into(),
            encoding: "utf-8".into(),
            content,
        }
    }

    pub fn hash(&self) -> Result<String, VcoError> {
        canonical_hash(self)
    }
}
