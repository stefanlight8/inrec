use std::io::Write;

use crate::{event::Event, format::error::FormatError};

use super::{MAGIC, VERSION};

pub fn write_header<W: Write>(writer: &mut W) -> Result<(), FormatError> {
    writer.write_all(MAGIC)?;
    writer.write_all(&VERSION.to_le_bytes())?;

    Ok(())
}

pub fn write_chunk<W: Write>(writer: &mut W, events: &[Event]) -> Result<(), FormatError> {
    let payload = postcard::to_stdvec(events)?;

    let len = payload.len() as u32;

    writer.write_all(&len.to_le_bytes())?;
    writer.write_all(&payload)?;

    Ok(())
}
