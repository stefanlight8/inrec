mod color;
mod config;
mod encoder;
mod key;
mod keyboard;
mod shapes;
mod state;
mod utils;

use std::path::PathBuf;

use anyhow::Result;
use tiny_skia::Pixmap;

use crate::{
    config::{layout::Layout, style::Style},
    key::draw_key,
    keyboard::Keyboard,
    state::State,
};

pub fn render_png(layout: PathBuf, style: Option<PathBuf>, output: PathBuf) -> Result<()> {
    let layout = Layout::load_file(layout)?;
    let padding = layout.padding.unwrap_or(0.0);

    let style = style.as_ref().map_or_else(Style::default, |path| {
        Style::load_file(path).unwrap_or_default()
    });

    let mut state = State::new(style);
    let keyboard = Keyboard::from_layout(&layout);

    let width = (keyboard.size.width() + padding).ceil() as u32;
    let height = (keyboard.size.height() + padding).ceil() as u32;

    let mut pixmap = Pixmap::new(width, height).unwrap();

    for (key, bounds) in keyboard.keys {
        draw_key(&mut pixmap, &state, key, bounds);
    }

    pixmap.save_png(output)?;

    Ok(())
}
