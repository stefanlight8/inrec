use std::io::Read;

use crate::{event::Event, format::error::FormatError};

use super::{MAGIC, VERSION};

pub fn read_header<R: Read>(reader: &mut R) -> Result<(), FormatError> {
    let mut magic = [0u8; 4];

    reader.read_exact(&mut magic)?;

    if &magic != MAGIC {
        return Err(FormatError::InvalidMagic);
    }

    let mut version = [0u8; 2];

    reader.read_exact(&mut version)?;

    let version = u16::from_le_bytes(version);

    if version != VERSION {
        return Err(FormatError::InvalidVersion(version));
    }

    Ok(())
}

pub fn read_chunk<R: Read>(reader: &mut R) -> Result<Vec<Event>, FormatError> {
    let mut len = [0u8; 4];
    reader.read_exact(&mut len)?;

    let len = u32::from_le_bytes(len) as usize;

    let mut payload = vec![0u8; len];

    reader.read_exact(&mut payload)?;

    Ok(postcard::from_bytes(&payload)?)
}
