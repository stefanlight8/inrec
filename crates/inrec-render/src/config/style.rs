use std::{collections::HashMap, path::Path};

use anyhow::Error;
use serde::{Deserialize, Serialize};

use crate::{color::Color, utils::load_toml};

#[derive(Debug, Serialize, Deserialize)]
pub struct Style {
    pub font_family_name: String,
    pub font_typeface_index: usize,
    pub font_size: f32,
    pub key_style: KeyStyle,
    pub custom_labels: HashMap<inrec_core::Key, String>,
}

impl Style {
    pub fn load_file(path: impl AsRef<Path>) -> Result<Self, Error> {
        load_toml(path)
    }
}

impl Default for Style {
    fn default() -> Self {
        Style {
            font_family_name: String::from("Fira Code"),
            font_typeface_index: 1,
            font_size: 40.0,
            key_style: KeyStyle::default(),
            custom_labels: HashMap::new(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct KeyStyle {
    pub normal: KeyAppearance,
    pub pressed: KeyAppearance,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct KeyAppearance {
    pub background_color: Color,
    pub stroke_color: Color,
    pub stroke_width: f32,
    pub corner_radius: f32,
    pub text_color: Color,
}

impl Default for KeyStyle {
    fn default() -> Self {
        KeyStyle {
            normal: KeyAppearance {
                background_color: Color(0, 0, 0, 0),
                stroke_color: Color(255, 255, 255, 255),
                stroke_width: 2.0,
                corner_radius: 20.0,
                text_color: Color(255, 255, 255, 255),
            },
            pressed: KeyAppearance {
                background_color: Color(255, 255, 255, 255),
                stroke_color: Color(255, 255, 255, 255),
                stroke_width: 2.0,
                corner_radius: 20.0,
                text_color: Color(255, 0, 0, 0),
            },
        }
    }
}
