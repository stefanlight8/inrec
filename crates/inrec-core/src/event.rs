use serde::{Deserialize, Serialize};

use crate::key::Key;

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub enum EventType {
    KeyDown(Key),
    KeyUp(Key),
    End { duration: u32, event_amount: u64 },
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Event {
    pub delta_ns: u64,
    pub event_type: EventType,
}
