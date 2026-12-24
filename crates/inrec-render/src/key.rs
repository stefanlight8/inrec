use tiny_skia::{
    FillRule, Paint, PathBuilder, Pixmap, Rect, Shader::SolidColor, Stroke, Transform,
};

use crate::{shapes::rounded_rect::rounded_rect, state::State};

pub fn draw_key(pixmap: &mut Pixmap, state: &State, key: inrec_core::Key, bounds: Rect) {
    let appearance = if state.pressed_keys.contains(&key) {
        &state.style.key_style.pressed
    } else {
        &state.style.key_style.normal
    };

    let path = if appearance.corner_radius > 0.0 {
        rounded_rect(
            bounds.x(),
            bounds.y(),
            bounds.width(),
            bounds.height(),
            appearance.corner_radius,
        )
    } else {
        PathBuilder::from_rect(bounds)
    };

    if appearance.stroke_width > 0.0 {
        let paint = Paint {
            shader: SolidColor(appearance.stroke_color.into()),
            ..Default::default()
        };
        let stroke = Stroke {
            width: appearance.stroke_width,
            ..Default::default()
        };

        pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }

    let paint = Paint {
        shader: SolidColor(appearance.background_color.into()),
        ..Default::default()
    };
    pixmap.fill_path(
        &path,
        &paint,
        FillRule::Winding,
        Transform::identity(),
        None,
    );
}
