//! Win32 resources for the MSVC linker. The CLI build script and native
//! package compiler share one ICO directory reader and record writer.
//! See <https://learn.microsoft.com/windows/win32/menurc/resourceheader>
//! and <https://devblogs.microsoft.com/oldnewthing/20120720-00/?p=7083>.

use crate::Result;

const HEADER_SIZE: usize = 6;
const ENTRY_SIZE: usize = 16;
const ENTRY_LIMIT: usize = 16;

pub(crate) struct Directory<'a> {
    header: &'a [u8],
    pub(crate) images: Vec<(&'a [u8], &'a [u8])>,
}

pub(crate) fn directory(bytes: &[u8]) -> Result<Directory<'_>> {
    let header = bytes.get(..HEADER_SIZE).ok_or("ICO header is truncated")?;
    if u16::from_le_bytes([header[0], header[1]]) != 0
        || u16::from_le_bytes([header[2], header[3]]) != 1
    {
        return Err("ICO header must identify an icon resource".into());
    }
    let count = usize::from(u16::from_le_bytes([header[4], header[5]]));
    if !(1..=ENTRY_LIMIT).contains(&count) {
        return Err("ICO must contain 1..=16 image entries".into());
    }
    let table_size = HEADER_SIZE
        .checked_add(
            count
                .checked_mul(ENTRY_SIZE)
                .ok_or("ICO entry table overflows")?,
        )
        .ok_or("ICO entry table overflows")?;
    if bytes.len() < table_size {
        return Err("ICO entry table is truncated".into());
    }

    let mut images = Vec::with_capacity(count);
    let mut ranges = [(0_u64, 0_u64); ENTRY_LIMIT];
    for index in 0..count {
        let start = HEADER_SIZE + index * ENTRY_SIZE;
        let entry = bytes
            .get(start..start + ENTRY_SIZE)
            .ok_or("ICO entry is truncated")?;
        if entry[3] != 0 {
            return Err("ICO entry reserved byte must be zero".into());
        }
        let payload_size = u64::from(little_endian(
            entry.get(8..12).ok_or("ICO payload size is truncated")?,
        )?);
        let payload_offset = u64::from(little_endian(
            entry.get(12..16).ok_or("ICO payload offset is truncated")?,
        )?);
        let table_size = u64::try_from(table_size)?;
        let payload_end = payload_offset
            .checked_add(payload_size)
            .ok_or("ICO image range overflows")?;
        if payload_size == 0
            || payload_offset < table_size
            || payload_end > u64::try_from(bytes.len())?
        {
            return Err("ICO image range is outside the file".into());
        }
        for &(previous_start, previous_end) in ranges.iter().take(index) {
            if payload_offset < previous_end && previous_start < payload_end {
                return Err("ICO image ranges overlap".into());
            }
        }
        ranges[index] = (payload_offset, payload_end);
        let payload = bytes
            .get(usize::try_from(payload_offset)?..usize::try_from(payload_end)?)
            .ok_or("ICO image range is not addressable")?;
        images.push((entry, payload));
    }
    Ok(Directory { header, images })
}

fn little_endian(bytes: &[u8]) -> Result<u32> {
    Ok(u32::from_le_bytes(bytes.try_into()?))
}

impl Directory<'_> {
    /// Each 16-byte ICONDIRENTRY becomes a 14-byte GRPICONDIRENTRY by
    /// replacing its file offset with a one-based WORD image ordinal.
    /// The original PNG and first twelve bytes of each entry are invariant.
    pub(crate) fn encode(&self) -> Result<Vec<u8>> {
        const RT_ICON: u16 = 3;
        const RT_GROUP_ICON: u16 = 14;
        // Match the SDK's default US-English .rc language and the flags
        // MOVEABLE | DISCARDABLE, plus PURE on the group directory.
        const LANGUAGE: u16 = 0x0409;
        const IMAGE_FLAGS: u16 = 0x0010 | 0x1000;
        const GROUP_FLAGS: u16 = IMAGE_FLAGS | 0x0020;
        let mut output = Vec::new();
        record(&mut output, 0, 0, 0, 0, &[])?;
        let mut group = self.header.to_vec();
        for (index, (entry, png)) in self.images.iter().enumerate() {
            let ordinal = u16::try_from(index + 1)?;
            group.extend_from_slice(&entry[..12]);
            group.extend_from_slice(&ordinal.to_le_bytes());
            record(&mut output, RT_ICON, ordinal, IMAGE_FLAGS, LANGUAGE, png)?;
        }
        record(&mut output, RT_GROUP_ICON, 1, GROUP_FLAGS, LANGUAGE, &group)?;
        Ok(output)
    }
}

/// With two ordinal identifiers the header is exactly eight DWORDs.
/// The next header starts on a DWORD boundary, outside `DataSize`.
fn record(
    out: &mut Vec<u8>,
    kind: u16,
    id: u16,
    flags: u16,
    language: u16,
    data: &[u8],
) -> Result<()> {
    out.extend_from_slice(&u32::try_from(data.len())?.to_le_bytes());
    out.extend_from_slice(&32u32.to_le_bytes());
    for word in [
        u16::MAX,
        kind,
        u16::MAX,
        id,
        0,
        0,
        flags,
        language,
        0,
        0,
        0,
        0,
    ] {
        out.extend_from_slice(&word.to_le_bytes());
    }
    out.extend_from_slice(data);
    out.resize(out.len().next_multiple_of(4), 0);
    Ok(())
}
