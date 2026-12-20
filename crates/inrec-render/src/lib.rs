mod color;
mod config;
mod encoder;
mod key;
mod keyboard;
mod state;
mod utils;

use std::{fs::File, io::BufReader, path::Path};

use anyhow::Error;
use inrec_core::{
    Event,
    event::EventType,
    format::read::{read_chunk, read_header},
};
use skia_safe::{Color, Font, FontMgr, surfaces::raster_n32_premul};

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
    let fps = fps.unwrap_or(60);

    let layout = Layout::load_file(layout_path)?;
    println!("loaded layout: {}", toml::to_string_pretty(&layout)?);
    let style = style_path.as_ref().map_or_else(Style::default, |path| {
        Style::load_file(path).unwrap_or_default()
    });
    println!("loaded style: {}", toml::to_string_pretty(&style)?);

    let mut events: Vec<Event> = Vec::new();
    println!("reading {}", input.as_ref().display());
    let file = File::open(input)?;
    let mut reader = BufReader::new(file);

    read_header(&mut reader)?;
    while let Some(mut chunk) = read_chunk(&mut reader)? {
        events.append(&mut chunk);
    }
    println!("events: {:?}", events);

    let fontmgr = FontMgr::new();
    let typeface = fontmgr
        .match_family(&style.font_family_name)
        .new_typeface(style.font_typeface_index)
        .unwrap();
    let font = Font::from_typeface(typeface, Some(style.font_size));

    let mut state = State::new(style, font);
    let keyboard = KeyboardView::from_layout(&layout);

    let size = keyboard.bounds.size().to_ceil();

    let width = size.width as u32;
    let height = size.height as u32;
    let mut pixels = vec![0u8; (width * height * 4) as usize];

    let mut surface = raster_n32_premul(size).unwrap();
    let image_info = surface.image_info();
    let mut encoder = FfmpegEncoder::new(output, width, height, fps)?;

    let duration_us = events.last().unwrap().delta_us;

    let mut event_index = 0;
    let mut frame = 0u64;

    loop {
        let current_time = frame * 1_000_000 / fps as u64;

        if current_time > duration_us {
            break;
        }

        while event_index < events.len() && events[event_index].delta_us <= current_time {
            match events[event_index].event_type {
                EventType::KeyDown(key) => {
                    state.pressed_keys.insert(key);
                }
                EventType::KeyUp(key) => {
                    state.pressed_keys.remove(&key);
                }
            }

            event_index += 1;
        }

        let canvas = surface.canvas();
        canvas.clear(Color::TRANSPARENT);
        keyboard.draw(&state, &canvas);

        surface.read_pixels(&image_info, &mut pixels, image_info.min_row_bytes(), (0, 0));

        encoder.write_frame(&pixels)?;

        frame += 1;
    }

    encoder.finish()?;

    Ok(())
}
