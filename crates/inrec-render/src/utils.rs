use std::path::Path;

use anyhow::Error;
use inrec_core::Key;
use serde::Deserialize;

pub fn load_toml<T: for<'de> Deserialize<'de>>(path: impl AsRef<Path>) -> Result<T, Error> {
    let data = std::fs::read_to_string(path)?;
    Ok(toml::from_str(&data)?)
}

pub const fn key_label(key: &Key) -> &'static str {
    match key {
        Key::Escape => "Esc",

        Key::BackQuote => "`",
        Key::Num(0) => "0",
        Key::Num(1) => "1",
        Key::Num(2) => "2",
        Key::Num(3) => "3",
        Key::Num(4) => "4",
        Key::Num(5) => "5",
        Key::Num(6) => "6",
        Key::Num(7) => "7",
        Key::Num(8) => "8",
        Key::Num(9) => "9",
        Key::Minus => "-",
        Key::Equal => "=",
        Key::Backspace => "Backspace",

        Key::Tab => "Tab",
        Key::KeyQ => "Q",
        Key::KeyW => "W",
        Key::KeyE => "E",
        Key::KeyR => "R",
        Key::KeyT => "T",
        Key::KeyY => "Y",
        Key::KeyU => "U",
        Key::KeyI => "I",
        Key::KeyO => "O",
        Key::KeyP => "P",
        Key::LeftBracket => "[",
        Key::RightBracket => "]",
        Key::BackSlash => "\\",
        Key::IntlBackslash => "Intl\\",

        Key::KeyA => "A",
        Key::KeyS => "S",
        Key::KeyD => "D",
        Key::KeyF => "F",
        Key::KeyG => "G",
        Key::KeyH => "H",
        Key::KeyJ => "J",
        Key::KeyK => "K",
        Key::KeyL => "L",
        Key::SemiColon => ";",
        Key::Quote => "'",
        Key::Return => "Enter",

        Key::ShiftLeft | Key::ShiftRight => "Shift",

        Key::KeyZ => "Z",
        Key::KeyX => "X",
        Key::KeyC => "C",
        Key::KeyV => "V",
        Key::KeyB => "B",
        Key::KeyN => "N",
        Key::KeyM => "M",
        Key::Comma => ",",
        Key::Dot => ".",
        Key::Slash => "/",

        Key::ControlLeft | Key::ControlRight => "Ctrl",
        Key::MetaLeft | Key::MetaRight => "Meta",
        Key::AltLeft | Key::AltRight => "Alt",
        Key::Space => "Space",

        Key::LeftArrow => "←",
        Key::RightArrow => "→",
        Key::UpArrow => "↑",
        Key::DownArrow => "↓",

        Key::Insert => "Insert",
        Key::Delete => "Delete",
        Key::Home => "Home",
        Key::End => "End",
        Key::PageUp => "PageUp",
        Key::PageDown => "PageDown",

        Key::CapsLock => "CapsLock",
        Key::NumLock => "NumLock",
        Key::ScrollLock => "ScrollLock",
        Key::PrintScreen => "PrintScreen",
        Key::Pause => "Pause",

        Key::F(1) => "F1",
        Key::F(2) => "F2",
        Key::F(3) => "F3",
        Key::F(4) => "F4",
        Key::F(5) => "F5",
        Key::F(6) => "F6",
        Key::F(7) => "F7",
        Key::F(8) => "F8",
        Key::F(9) => "F9",
        Key::F(10) => "F10",
        Key::F(11) => "F11",
        Key::F(12) => "F12",
        Key::F(13) => "F13",

        Key::Kp(0) => "Num0",
        Key::Kp(1) => "Num1",
        Key::Kp(2) => "Num2",
        Key::Kp(3) => "Num3",
        Key::Kp(4) => "Num4",
        Key::Kp(5) => "Num5",
        Key::Kp(6) => "Num6",
        Key::Kp(7) => "Num7",
        Key::Kp(8) => "Num8",
        Key::Kp(9) => "Num9",

        Key::KpReturn => "NumEnter",
        Key::KpPlus => "Num+",
        Key::KpMinus => "Num-",
        Key::KpMultiply => "Num*",
        Key::KpDivide => "Num/",
        Key::KpDelete => "NumDel",

        _ => "Unknown",
    }
}
