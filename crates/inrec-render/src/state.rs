use skia_safe::Font;

use crate::config::style::Style;

pub struct State {
    pub style: Style,
    pub font: Font,
}

impl State {
    pub fn new(style: Style, font: Font) -> Self {
        State { style, font }
    }
}
