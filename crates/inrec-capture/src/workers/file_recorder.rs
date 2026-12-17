use std::{fs::File, time::Duration};

use crossbeam_channel::{Receiver, select};

use crate::{event::InputEvent, input_monitor::InputMonitor, recorder::Recorder};

pub fn file_recorder(
    rx: Receiver<InputEvent>,
    mut input_monitor: InputMonitor,
    mut recorder: Recorder<File>,
) {
    loop {
        select! {
            recv(rx) -> event => {
                // dirty
                // TODO: add error tracing here
                if let Ok(event) = event {
                    if let Some(event) = input_monitor.process(event) {
                        recorder.record(event);
                    }
                }
            }

            default(Duration::from_millis(150)) => {
                recorder.flush().unwrap();
            }
        }
    }
}
