use std::collections::HashMap;

use skia_safe::{Canvas, Rect};

use crate::{
    config::layout::{Item, Layout},
    key::KeyView,
    state::State,
};

pub struct KeyboardView {
    pub bounds: Rect,
    pub keys: HashMap<inrec_core::Key, KeyView>,
}

impl KeyboardView {
    pub fn from_layout(layout: &Layout) -> Self {
        let mut keys = HashMap::new();
        let mut max_width: f32 = 0.0;
        let padding = layout.gap;

        let mut y = padding;

        for row in &layout.rows {
            let mut x = padding;

            for item in &row.0 {
                match item {
                    Item::Key(key) => {
                        let rect = Rect::from_xywh(x, y, layout.unit, layout.unit);

                        keys.insert(*key, KeyView::new(*key, rect));

                        x += layout.unit + layout.gap;
                    }

                    Item::CustomKey { key, width } => {
                        let w = layout.unit * *width;
                        let rect = Rect::from_xywh(x, y, w, layout.unit);

                        keys.insert(*key, KeyView::new(*key, rect));

                        x += w + layout.gap;
                    }

                    Item::Space { width } => {
                        x += layout.unit * *width + layout.gap;
                    }
                }
            }

            if x > 0.0 {
                x -= layout.gap;
            }

            max_width = max_width.max(x);

            y += layout.unit + layout.gap;
        }

        let height = if y > 0.0 { y - layout.gap } else { 0.0 };

        Self {
            bounds: Rect::from_xywh(0.0, 0.0, max_width + padding, height + padding),
            keys,
        }
    }

    pub fn draw(&self, state: &State, canvas: &Canvas) {
        for (_, view) in &self.keys {
            view.draw(state, canvas);
        }
    }

    pub fn press(&mut self, key: inrec_core::Key) {
        if let Some(view) = self.keys.get_mut(&key) {
            view.pressed = true;
        }
    }

    pub fn unpress(&mut self, key: inrec_core::Key) {
        if let Some(view) = self.keys.get_mut(&key) {
            view.pressed = false;
        }
    }
}
