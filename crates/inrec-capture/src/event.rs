use inrec_core::event::EventType;

#[derive(Debug)]
pub struct InputEvent {
    pub timestamp: std::time::Instant,
    pub event_type: EventType,
}
