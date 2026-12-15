use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Color(pub u8, pub u8, pub u8, pub u8);

impl Into<skia_safe::Color> for Color {
    fn into(self) -> skia_safe::Color {
        skia_safe::Color::from_argb(self.0, self.1, self.2, self.3)
    }
}
