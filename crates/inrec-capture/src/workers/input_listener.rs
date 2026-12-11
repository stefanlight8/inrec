use std::time::Instant;

use anyhow::Error;
use crossbeam_channel::Sender;

use crate::{convert::convert_event_type, event::InputEvent};

pub fn input_listener(tx: Sender<InputEvent>) -> Result<(), Error> {
    let callback = move |event: rdev::Event| {
        if let Some(event_type) = convert_event_type(event.event_type) {
            let event = InputEvent {
                timestamp: Instant::now(),
                event_type,
            };

            println!("{:?}", event);

            if tx.send(event).is_err() {
                eprintln!("Receiver dropped");
            }
        }
    };

    if let Err(error) = rdev::listen(callback) {
        eprintln!("rdev error: {:?}", error);
    }

    Ok(())
}
