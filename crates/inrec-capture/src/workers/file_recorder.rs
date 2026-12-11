use std::{fs::File, time::Duration};

use crossbeam_channel::{Receiver, select};

use crate::{event::InputEvent, recorder::Recorder};

pub fn file_recorder(rx: Receiver<InputEvent>, mut recorder: Recorder<File>) {
    loop {
        select! {
            recv(rx) -> event => {
                if let Ok(event) = event {
                    recorder.record(event);
                }
            }

            default(Duration::from_millis(150)) => {
                recorder.flush().unwrap();
            }
        }
    }
}
