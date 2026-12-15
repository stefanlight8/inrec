use skia_safe::{Canvas, Paint, PaintStyle, Point, RRect, Rect, utils::text_utils::Align};

use crate::{state::State, utils::key_label};

pub struct KeyView {
    pub key: inrec_core::Key,
    pub bounds: Rect,
    pub pressed: bool,
}

impl KeyView {
    pub fn new(key: inrec_core::Key, bounds: Rect) -> Self {
        KeyView {
            key,
            bounds,
            pressed: false,
        }
    }

    pub fn draw(&self, state: &State, canvas: &Canvas) {
        let style = &state.style;
        let key_style = if self.pressed {
            &style.key_style.pressed
        } else {
            &style.key_style.normal
        };
        let rrect = RRect::new_rect_xy(
            &self.bounds,
            key_style.corner_radius,
            key_style.corner_radius,
        );

        let mut body_paint = Paint::default();
        body_paint.set_color(key_style.background_color);
        body_paint.set_anti_alias(true);
        // TODO[0]: make a sort of global paint in state as default settings for all paints
        canvas.draw_rrect(&rrect, &body_paint);

        if key_style.stroke_width > 0.0 {
            let mut stroke_paint = Paint::default();
            stroke_paint.set_style(PaintStyle::Stroke);
            stroke_paint.set_color(key_style.stroke_color);
            stroke_paint.set_stroke_width(key_style.stroke_width);
            stroke_paint.set_anti_alias(true); // TODO[0]
            canvas.draw_rrect(&rrect, &stroke_paint);
        }

        let mut text_paint = Paint::default();
        text_paint.set_color(key_style.text_color);

        let metrics = state.font_metrics;
        let center = self.bounds.center();

        canvas.draw_text_align(
            style
                .custom_labels
                .get(&self.key)
                .map(String::as_str)
                .unwrap_or(key_label(&self.key)),
            Point::new(
                center.x,
                center.y - (metrics.ascent + metrics.descent) / 2.0,
            ),
            &state.font,
            &text_paint,
            Align::Center,
        );
    }
}
