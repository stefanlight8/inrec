mod color;
mod config;
mod encoder;
mod key;
mod keyboard;
mod state;
mod utils;

use std::path::Path;

use anyhow::Error;
use skia_safe::{EncodedImageFormat, Font, FontMgr, surfaces::raster_n32_premul};

use crate::{
    config::{layout::Layout, style::Style},
    keyboard::KeyboardView,
    state::State,
};

pub fn run(
    layout_path: impl AsRef<Path>,
    style_path: Option<impl AsRef<Path>>,
) -> Result<(), Error> {
    let fontmgr = FontMgr::new();

    let style = style_path.as_ref().map_or_else(Style::default, |path| {
        Style::load_file(path).unwrap_or_default()
    });
    let layout = Layout::load_file(layout_path)?;

    let typeface = fontmgr
        .match_family(&style.font_family_name)
        .new_typeface(style.font_typeface_index)
        .unwrap();
    let font = Font::from_typeface(typeface, Some(style.font_size));

    let state = State::new(style, font);

    let keyboard = KeyboardView::from_layout(&layout);

    let mut surface = raster_n32_premul(keyboard.bounds.size().to_ceil()).unwrap();
    let canvas = surface.canvas();

    keyboard.draw(&state, &canvas);

    Ok(())
}
