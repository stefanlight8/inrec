use std::{io::Write, time::Instant};

use anyhow::Error;
use inrec_core::{Event, format::write::write_chunk};

use crate::event::InputEvent;

pub struct Recorder<W: Write> {
    writer: W,
    start: Instant,
    buffer: Vec<Event>,
}

impl<W: Write> Recorder<W> {
    pub fn new(writer: W) -> Self {
        Recorder {
            writer,
            start: Instant::now(),
            buffer: Vec::new(),
        }
    }

    pub fn record(&mut self, event: InputEvent) {
        let event = Event {
            delta_us: event.timestamp.duration_since(self.start).as_micros() as u64,
            event_type: event.event_type,
        };
        self.buffer.push(event);
    }

    pub fn flush(&mut self) -> Result<(), Error> {
        if self.buffer.is_empty() {
            return Ok(());
        }

        write_chunk(&mut self.writer, &self.buffer)?;

        self.buffer.clear();

        Ok(())
    }
}

impl<W: Write> Drop for Recorder<W> {
    fn drop(&mut self) {
        let _ = self.flush(); // TODO: trace
    }
}
