use std::collections::HashSet;

use crate::config::style::Style;

pub struct State {
    pub style: Style,
    pub pressed_keys: HashSet<inrec_core::Key>,
}

impl State {
    pub fn new(style: Style) -> Self {
        State {
            style,
            pressed_keys: HashSet::new(),
        }
    }
}
