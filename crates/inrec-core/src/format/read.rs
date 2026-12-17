use std::io::Read;

use crate::{
    event::Event,
    format::{MAGIC, VERSION, error::FormatError},
};

pub fn read_header<R: Read>(reader: &mut R) -> Result<(), FormatError> {
    let mut magic = [0u8; 4];

    reader.read_exact(&mut magic)?;

    println!("magic: {:?}", magic);

    if &magic != MAGIC {
        return Err(FormatError::InvalidMagic);
    }

    let mut version = [0u8; 2];

    reader.read_exact(&mut version)?;

    let version = u16::from_le_bytes(version);

    println!("version: {:?}", version);

    if version != VERSION {
        return Err(FormatError::InvalidVersion(version));
    }

    Ok(())
}

pub fn read_chunk<R: Read>(reader: &mut R) -> Result<Option<Vec<Event>>, FormatError> {
    let mut len = [0u8; 4];

    match reader.read_exact(&mut len) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
            return Ok(None);
        }
        Err(e) => {
            return Err(e.into());
        }
    }

    let len = u32::from_le_bytes(len) as usize;
    let mut payload = vec![0u8; len];

    reader.read_exact(&mut payload)?;

    Ok(Some(postcard::from_bytes(&payload)?))
}
