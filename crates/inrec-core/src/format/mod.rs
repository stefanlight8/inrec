pub mod error;
pub mod read;
pub mod write;

/// file magic
pub const MAGIC: &[u8; 4] = b"IR00";
/// data version
pub const VERSION: u16 = 1;
