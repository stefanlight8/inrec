use std::path::Path;

use anyhow::Error;
use serde::{Deserialize, Serialize};

use crate::utils::load_toml;

#[derive(Debug, Serialize, Deserialize)]
pub struct Layout {
    pub unit: f32,
    pub gap: f32,
    pub rows: Vec<Row>,
    pub padding: Option<f32>,
}

impl Layout {
    pub fn load_file(path: impl AsRef<Path>) -> Result<Self, Error> {
        load_toml(path)
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Item {
    Key(inrec_core::Key),
    CustomKey {
        key: inrec_core::Key,
        #[serde(default = "default_size")]
        width: f32,
    },
    Space {
        #[serde(default = "default_size")]
        width: f32,
    },
}

#[allow(dead_code)]
const fn default_size() -> f32 {
    1.0
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Row(pub Vec<Item>);
