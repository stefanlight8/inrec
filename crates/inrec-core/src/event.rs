use serde::{Deserialize, Serialize};

use crate::key::Key;

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub enum EventType {
    KeyDown(Key),
    KeyUp(Key),
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Event {
    pub delta_us: u64,
    pub event_type: EventType,
}
