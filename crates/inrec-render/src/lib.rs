mod color;
mod config;
mod encoder;
mod key;
mod keyboard;
mod state;
mod utils;

use std::{fs::File, io::BufReader, path::Path};

use anyhow::Error;
use inrec_core::{Event, format::read::read_chunk};
use skia_safe::{Font, FontMgr, surfaces::raster_n32_premul};

use crate::{
    config::{layout::Layout, style::Style},
    encoder::FfmpegEncoder,
    keyboard::KeyboardView,
    state::State,
};

pub fn run(
    input: impl AsRef<Path>,
    output: impl AsRef<Path>,
    layout_path: impl AsRef<Path>,
    style_path: Option<impl AsRef<Path>>,
    fps: Option<u32>,
) -> Result<(), Error> {
    let style = style_path.as_ref().map_or_else(Style::default, |path| {
        Style::load_file(path).unwrap_or_default()
    });
    let layout = Layout::load_file(layout_path)?;

    let mut events: Vec<Event> = Vec::new();
    let file = File::open(input)?;
    let mut reader = BufReader::new(file);
    while let Some(mut chunk) = read_chunk(&mut reader)? {
        events.append(&mut chunk);
    }

    let fontmgr = FontMgr::new();
    let typeface = fontmgr
        .match_family(&style.font_family_name)
        .new_typeface(style.font_typeface_index)
        .unwrap();
    let font = Font::from_typeface(typeface, Some(style.font_size));

    let state = State::new(style, font);

    let keyboard = KeyboardView::from_layout(&layout);

    let size = keyboard.bounds.size().to_ceil();

    let width = size.width as u32;
    let height = size.height as u32;
    let mut pixels = vec![0u8; (width * height * 4) as usize];

    let mut surface = raster_n32_premul(size).unwrap();
    let image_info = surface.image_info();
    let mut encoder = FfmpegEncoder::new(output, width, height, fps.unwrap_or(60))?;

    loop {
        let canvas = surface.canvas();
        keyboard.draw(&state, &canvas);

        surface.read_pixels(&image_info, &mut pixels, image_info.min_row_bytes(), (0, 0));
        encoder.write_frame(&pixels)?;
    }

    encoder.finish()?;

    Ok(())
}
