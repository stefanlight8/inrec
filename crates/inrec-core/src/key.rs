use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Space,
    Enter,
    Backspace,
    Tab,
    Shift,
    Control,
    Alt,
    Meta,
    Function(u8),
    Unknown(u16),
}
