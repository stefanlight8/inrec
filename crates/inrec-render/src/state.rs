use skia_safe::{Font, FontMetrics};

use crate::config::style::Style;

pub struct State {
    pub style: Style,
    pub font: Font,
    pub font_metrics: FontMetrics,
}

impl State {
    pub fn new(style: Style, font: Font) -> Self {
        State {
            style,
            font_metrics: font.metrics().1,
            font,
        }
    }
}
