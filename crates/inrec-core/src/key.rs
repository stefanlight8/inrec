use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum Key {
    Escape,

    BackQuote,
    Num(u8),
    Minus,
    Equal,
    Backspace,

    Tab,
    KeyQ,
    KeyW,
    KeyE,
    KeyR,
    KeyT,
    KeyY,
    KeyU,
    KeyI,
    KeyO,
    KeyP,
    LeftBracket,
    RightBracket,
    BackSlash,
    IntlBackslash,

    KeyA,
    KeyS,
    KeyD,
    KeyF,
    KeyG,
    KeyH,
    KeyJ,
    KeyK,
    KeyL,
    SemiColon,
    Quote,
    Return,

    ShiftLeft,
    KeyZ,
    KeyX,
    KeyC,
    KeyV,
    KeyB,
    KeyN,
    KeyM,
    Comma,
    Dot,
    Slash,
    ShiftRight,

    ControlLeft,
    MetaLeft,
    AltLeft,
    Space,
    AltRight,
    MetaRight,
    ControlRight,

    // arrows
    LeftArrow,
    RightArrow,
    UpArrow,
    DownArrow,

    // navigation
    Insert,
    Delete,
    Home,
    End,
    PageUp,
    PageDown,

    // locks / system
    CapsLock,
    NumLock,
    ScrollLock,
    PrintScreen,
    Pause,

    // function keys
    F(u8),

    // numpad
    Kp(u8),
    KpReturn,
    KpPlus,
    KpMinus,
    KpMultiply,
    KpDivide,
    KpDelete,

    Unknown(u32),
}
