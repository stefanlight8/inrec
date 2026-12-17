use std::collections::HashSet;

use inrec_core::{Key, event::EventType};

use crate::event::InputEvent;

pub struct InputMonitor {
    pressed: HashSet<Key>,
}

impl InputMonitor {
    pub fn new() -> Self {
        InputMonitor {
            pressed: HashSet::new(),
        }
    }

    pub fn process(&mut self, event: InputEvent) -> Option<InputEvent> {
        match event.event_type {
            EventType::KeyDown(key) => {
                if self.pressed.insert(key) {
                    Some(event)
                } else {
                    None
                }
            }

            EventType::KeyUp(key) => {
                self.pressed.remove(&key);
                Some(event)
            }

            _ => Some(event),
        }
    }
}
