use std::collections::HashSet;

use skia_safe::{Font, FontMetrics};

use crate::config::style::Style;

pub struct State {
    pub style: Style,
    pub font: Font,
    pub font_metrics: FontMetrics,
    pub pressed_keys: HashSet<inrec_core::Key>,
}

impl State {
    pub fn new(style: Style, font: Font) -> Self {
        State {
            style,
            font_metrics: font.metrics().1,
            font,
            pressed_keys: HashSet::new(),
        }
    }
}
