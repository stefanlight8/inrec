mod convert;
mod event;
mod input_monitor;
mod recorder;
mod workers;

use std::{fs::File, path::Path, thread};

use anyhow::Error;
use crossbeam_channel::unbounded;
use inrec_core::format::write::write_header;

use crate::{
    input_monitor::InputMonitor,
    recorder::Recorder,
    workers::{file_recorder, input_listener},
};

pub fn run(output_path: impl AsRef<Path>) -> Result<(), Error> {
    let (tx, rx) = unbounded();

    let mut file = File::create_new(output_path)?;
    write_header(&mut file)?;

    let input_listener = thread::spawn(move || input_listener(tx));
    let file_recorder = thread::spawn(move || {
        let recorder = Recorder::new(file);
        let input_monitor = InputMonitor::new();

        file_recorder(rx, input_monitor, recorder);
    });

    input_listener.join();
    file_recorder.join();

    Ok(())
}
