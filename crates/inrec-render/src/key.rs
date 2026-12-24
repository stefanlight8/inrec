use tiny_skia::{Paint, Pixmap, Rect, Shader::SolidColor, Transform};

use crate::state::State;

pub fn draw_key(pixmap: &mut Pixmap, state: &State, key: inrec_core::Key, bounds: Rect) {
    let paint = Paint {
        shader: SolidColor(state.style.key_style.pressed.background_color.into()),
        anti_alias: true,
        ..Default::default()
    };
    pixmap.fill_rect(bounds, &paint, Transform::identity(), None);
}
