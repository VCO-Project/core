use std::collections::BTreeMap;
use serde::{Deserialize, Serialize};
use crate::error::VcoError;
use crate::object::hash::canonical_hash;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Change {
    #[serde(rename = "type")]
    pub kind: String,
    pub parent: Vec<String>,
    pub author: String,
    pub time: String,
    pub message: String,
    pub tree: BTreeMap<String, String>,
}

impl Change {
    pub fn hash(&self) -> Result<String, VcoError> {
        canonical_hash(self)
    }
} 
