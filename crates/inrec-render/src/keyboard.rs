use tiny_skia::{Rect, Size};

use crate::config::layout::{Item, Layout};

pub struct Keyboard {
    pub size: Size,
    pub keys: Vec<(inrec_core::Key, Rect)>,
}

impl Keyboard {
    pub fn from_layout(layout: &Layout) -> Self {
        let gap = layout.gap;
        let padding = layout.padding.unwrap_or(0.0);
        let unit = layout.unit;

        let mut width = 0.0;
        let mut keys = Vec::new();

        let mut y = padding;

        for row in &layout.rows {
            let mut x = padding;

            for item in &row.0 {
                match item {
                    Item::Key(key) => {
                        let rect = Rect::from_xywh(x, y, unit, unit).unwrap();

                        keys.push((*key, rect));

                        x += unit + gap;
                    }
                    Item::CustomKey { key, width } => {
                        let width = width * unit;
                        let rect = Rect::from_xywh(x, y, width, unit).unwrap();

                        keys.push((*key, rect));

                        x += width + gap;
                    }
                    Item::Space { width } => {
                        x += layout.unit * width + layout.gap;
                    }
                }
            }

            if x > 0.0 {
                x -= gap;
            }

            width = x.max(width);
            y += unit + gap;
        }

        let height = if y > 0.0 { y - gap } else { 0.0 };

        Keyboard {
            size: Size::from_wh(width, height).unwrap(),
            keys,
        }
    }
}
