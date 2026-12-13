use inrec_core::{Key, event::EventType};

fn convert_key(key: rdev::Key) -> Key {
    match key {
        rdev::Key::Escape => Key::Escape,

        rdev::Key::BackQuote => Key::BackQuote,

        rdev::Key::Num0 => Key::Num(0),
        rdev::Key::Num1 => Key::Num(1),
        rdev::Key::Num2 => Key::Num(2),
        rdev::Key::Num3 => Key::Num(3),
        rdev::Key::Num4 => Key::Num(4),
        rdev::Key::Num5 => Key::Num(5),
        rdev::Key::Num6 => Key::Num(6),
        rdev::Key::Num7 => Key::Num(7),
        rdev::Key::Num8 => Key::Num(8),
        rdev::Key::Num9 => Key::Num(9),

        rdev::Key::Minus => Key::Minus,
        rdev::Key::Equal => Key::Equal,
        rdev::Key::Backspace => Key::Backspace,

        rdev::Key::Tab => Key::Tab,

        rdev::Key::KeyQ => Key::KeyQ,
        rdev::Key::KeyW => Key::KeyW,
        rdev::Key::KeyE => Key::KeyE,
        rdev::Key::KeyR => Key::KeyR,
        rdev::Key::KeyT => Key::KeyT,
        rdev::Key::KeyY => Key::KeyY,
        rdev::Key::KeyU => Key::KeyU,
        rdev::Key::KeyI => Key::KeyI,
        rdev::Key::KeyO => Key::KeyO,
        rdev::Key::KeyP => Key::KeyP,

        rdev::Key::LeftBracket => Key::LeftBracket,
        rdev::Key::RightBracket => Key::RightBracket,
        rdev::Key::BackSlash => Key::BackSlash,
        rdev::Key::IntlBackslash => Key::IntlBackslash,

        rdev::Key::CapsLock => Key::CapsLock,

        rdev::Key::KeyA => Key::KeyA,
        rdev::Key::KeyS => Key::KeyS,
        rdev::Key::KeyD => Key::KeyD,
        rdev::Key::KeyF => Key::KeyF,
        rdev::Key::KeyG => Key::KeyG,
        rdev::Key::KeyH => Key::KeyH,
        rdev::Key::KeyJ => Key::KeyJ,
        rdev::Key::KeyK => Key::KeyK,
        rdev::Key::KeyL => Key::KeyL,

        rdev::Key::SemiColon => Key::SemiColon,
        rdev::Key::Quote => Key::Quote,
        rdev::Key::Return => Key::Return,

        rdev::Key::ShiftLeft => Key::ShiftLeft,
        rdev::Key::ShiftRight => Key::ShiftRight,

        rdev::Key::KeyZ => Key::KeyZ,
        rdev::Key::KeyX => Key::KeyX,
        rdev::Key::KeyC => Key::KeyC,
        rdev::Key::KeyV => Key::KeyV,
        rdev::Key::KeyB => Key::KeyB,
        rdev::Key::KeyN => Key::KeyN,
        rdev::Key::KeyM => Key::KeyM,

        rdev::Key::Comma => Key::Comma,
        rdev::Key::Dot => Key::Dot,
        rdev::Key::Slash => Key::Slash,

        rdev::Key::ControlLeft => Key::ControlLeft,
        rdev::Key::ControlRight => Key::ControlRight,

        rdev::Key::MetaLeft => Key::MetaLeft,
        rdev::Key::MetaRight => Key::MetaRight,

        rdev::Key::Alt => Key::AltLeft,
        rdev::Key::AltGr => Key::AltRight,

        rdev::Key::Space => Key::Space,

        rdev::Key::LeftArrow => Key::LeftArrow,
        rdev::Key::RightArrow => Key::RightArrow,
        rdev::Key::UpArrow => Key::UpArrow,
        rdev::Key::DownArrow => Key::DownArrow,

        rdev::Key::Insert => Key::Insert,
        rdev::Key::Delete => Key::Delete,
        rdev::Key::Home => Key::Home,
        rdev::Key::End => Key::End,
        rdev::Key::PageUp => Key::PageUp,
        rdev::Key::PageDown => Key::PageDown,

        rdev::Key::NumLock => Key::NumLock,
        rdev::Key::ScrollLock => Key::ScrollLock,
        rdev::Key::PrintScreen => Key::PrintScreen,
        rdev::Key::Pause => Key::Pause,

        rdev::Key::F1 => Key::F(1),
        rdev::Key::F2 => Key::F(2),
        rdev::Key::F3 => Key::F(3),
        rdev::Key::F4 => Key::F(4),
        rdev::Key::F5 => Key::F(5),
        rdev::Key::F6 => Key::F(6),
        rdev::Key::F7 => Key::F(7),
        rdev::Key::F8 => Key::F(8),
        rdev::Key::F9 => Key::F(9),
        rdev::Key::F10 => Key::F(10),
        rdev::Key::F11 => Key::F(11),
        rdev::Key::F12 => Key::F(12),

        rdev::Key::Kp0 => Key::Kp(0),
        rdev::Key::Kp1 => Key::Kp(1),
        rdev::Key::Kp2 => Key::Kp(2),
        rdev::Key::Kp3 => Key::Kp(3),
        rdev::Key::Kp4 => Key::Kp(4),
        rdev::Key::Kp5 => Key::Kp(5),
        rdev::Key::Kp6 => Key::Kp(6),
        rdev::Key::Kp7 => Key::Kp(7),
        rdev::Key::Kp8 => Key::Kp(8),
        rdev::Key::Kp9 => Key::Kp(9),

        rdev::Key::KpReturn => Key::KpReturn,
        rdev::Key::KpPlus => Key::KpPlus,
        rdev::Key::KpMinus => Key::KpMinus,
        rdev::Key::KpMultiply => Key::KpMultiply,
        rdev::Key::KpDivide => Key::KpDivide,
        rdev::Key::KpDelete => Key::KpDelete,

        rdev::Key::Unknown(code) => Key::Unknown(code),
        rdev::Key::Function => todo!(),
    }
}

pub fn convert_event_type(event: rdev::EventType) -> Option<EventType> {
    match event {
        rdev::EventType::KeyPress(key) => Some(EventType::KeyDown(convert_key(key))),
        rdev::EventType::KeyRelease(key) => Some(EventType::KeyUp(convert_key(key))),
        _ => None,
    }
}
