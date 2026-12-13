//! Bounded PNG-in-ICO validation for native application shell branding.
//!
//! Verify the chunk envelope and decode each bounded image before passing
//! unchanged PNG bytes to the Windows linker and installer.
use crate::Result;
#[cfg(windows)]
use crate::manifest;
#[cfg(windows)]
use std::path::Path;

use super::ICON_LIMIT;

mod resource;
const PNG_SIGNATURE: &[u8; 8] = b"\x89PNG\r\n\x1a\n";

/// Take one snapshot before Cargo runs. Both linker and installer use it.
#[cfg(windows)]
pub(crate) fn source(root: &Path, relative_path: &str) -> Result<(Vec<u8>, Vec<u8>)> {
    let bytes = read(&manifest::source(root, relative_path)?)?;
    let resources = encode(&bytes)?;
    Ok((bytes, resources))
}

#[cfg(windows)]
pub(crate) fn validate_file(path: &Path) -> Result<()> {
    validate(&read(path)?)?;
    Ok(())
}

#[cfg(windows)]
fn read(path: &Path) -> Result<Vec<u8>> {
    crate::bounded_read::read_file(
        path,
        ICON_LIMIT,
        "application icon exceeds the 1 MiB budget",
    )
}

fn encode(bytes: &[u8]) -> Result<Vec<u8>> {
    validate(bytes)?.encode()
}

fn validate(bytes: &[u8]) -> Result<resource::Directory<'_>> {
    if u64::try_from(bytes.len())? > ICON_LIMIT {
        return Err("application icon exceeds the 1 MiB budget".into());
    }
    let directory = resource::directory(bytes)?;
    for &(entry, payload) in &directory.images {
        let width = dimension(entry[0]);
        let height = dimension(entry[1]);
        let (png_width, png_height) = png_dimensions(payload)?;
        if png_width != width || png_height != height {
            return Err("ICO entry dimensions differ from its PNG image".into());
        }
        decode(payload, width, height)?;
    }
    Ok(directory)
}

/// The envelope already limits each axis to 256. A PNG contains at most
/// four 16-bit channels per pixel. Decode one entry at a time and ignore
/// text and profile metadata, which do not participate in icon selection.
fn decode(payload: &[u8], width: u32, height: u32) -> Result<()> {
    const MAX_PIXELS_BYTES: usize = 256 * 256 * 4 * 2;
    let mut options = png::DecodeOptions::default();
    options.set_ignore_checksums(false);
    options.set_skip_ancillary_crc_failures(false);
    let mut decoder = png::Decoder::new_with_options(std::io::Cursor::new(payload), options);
    decoder.set_ignore_text_chunk(true);
    decoder.set_ignore_iccp_chunk(true);
    decoder.set_limits(png::Limits {
        bytes: usize::try_from(ICON_LIMIT)?,
    });
    let mut reader = decoder.read_info()?;
    if reader.info().animation_control.is_some() {
        return Err("ICO entries must be static PNG images".into());
    }
    let size = reader
        .output_buffer_size()
        .filter(|&size| size <= MAX_PIXELS_BYTES)
        .ok_or("decoded icon exceeds the PNG pixel limit")?;
    let frame = reader.next_frame(&mut vec![0; size])?;
    if (frame.width, frame.height, frame.buffer_size()) != (width, height, size) {
        return Err("decoded image differs from its ICO entry".into());
    }
    reader.finish()?;
    Ok(())
}

fn dimension(value: u8) -> u32 {
    if value == 0 { 256 } else { u32::from(value) }
}

fn png_dimensions(bytes: &[u8]) -> Result<(u32, u32)> {
    if bytes.get(..PNG_SIGNATURE.len()) != Some(PNG_SIGNATURE.as_slice()) {
        return Err("ICO images must use PNG encoding".into());
    }
    let mut cursor = PNG_SIGNATURE.len();
    let mut dimensions = None;
    let mut saw_data = false;
    loop {
        let chunk_header = bytes
            .get(cursor..cursor.checked_add(8).ok_or("PNG chunk offset overflows")?)
            .ok_or("PNG chunk header is truncated")?;
        let length = usize::try_from(big_endian(
            chunk_header
                .get(..4)
                .ok_or("PNG chunk length is truncated")?,
        )?)?;
        let data_start = cursor.checked_add(8).ok_or("PNG data offset overflows")?;
        let data_end = data_start
            .checked_add(length)
            .ok_or("PNG chunk length overflows")?;
        let chunk_end = data_end.checked_add(4).ok_or("PNG CRC offset overflows")?;
        if chunk_end > bytes.len() {
            return Err("PNG chunk is truncated".into());
        }
        let chunk_type = bytes
            .get(cursor + 4..cursor + 8)
            .ok_or("PNG chunk type is truncated")?;
        let crc = big_endian(
            bytes
                .get(data_end..chunk_end)
                .ok_or("PNG CRC is truncated")?,
        )?;
        if metis_core::crc32(&bytes[cursor + 4..data_end]) != crc {
            return Err("PNG chunk CRC does not match its data".into());
        }
        if cursor == PNG_SIGNATURE.len() {
            if chunk_type != b"IHDR" || length != 13 {
                return Err("PNG must begin with a 13-byte IHDR chunk".into());
            }
            let ihdr = bytes
                .get(data_start..data_end)
                .ok_or("PNG IHDR is truncated")?;
            let width = big_endian(ihdr.get(..4).ok_or("PNG width is truncated")?)?;
            let height = big_endian(ihdr.get(4..8).ok_or("PNG height is truncated")?)?;
            if !(1..=256).contains(&width) || !(1..=256).contains(&height) {
                return Err("PNG icon dimensions must be 1..=256".into());
            }
            dimensions = Some((width, height));
        } else if chunk_type == b"IHDR" {
            return Err("PNG contains a duplicate IHDR chunk".into());
        }
        if chunk_type == b"IDAT" {
            saw_data = true;
        }
        if chunk_type == b"IEND" {
            if length != 0 || chunk_end != bytes.len() || !saw_data {
                return Err("PNG IEND chunk is invalid or not final".into());
            }
            return dimensions.ok_or_else(|| "PNG is missing its IHDR chunk".into());
        }
        cursor = chunk_end;
    }
}

fn big_endian(bytes: &[u8]) -> Result<u32> {
    Ok(u32::from_be_bytes(bytes.try_into()?))
}

#[cfg(test)]
mod tests {
    use super::{PNG_SIGNATURE, validate};

    const PROJECT_MARK: &[u8] =
        include_bytes!("../../../../examples/browser/assets/metis-mark.ico");

    #[test]
    fn resources_match_llvm_and_follow_the_icon_directory() {
        let _trace = tracing::subscriber::set_default(
            tracing_subscriber::fmt()
                .with_test_writer()
                .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
                .finish(),
        );
        let _test = tracing::info_span!("resource_layout").entered();
        let reversed = tracing::info_span!("arrange").in_scope(|| {
            let mut ico = PROJECT_MARK.to_vec();
            for index in 0..16 {
                ico.swap(6 + index, 6 + 6 * 16 + index);
            }
            ico
        });
        let (original, reordered) = tracing::info_span!("act").in_scope(|| {
            (
                super::encode(PROJECT_MARK).expect("project mark"),
                super::encode(&reversed).expect("reordered mark"),
            )
        });
        let _assert = tracing::info_span!("assert").entered();
        // llvm-rc /FO mark.res mark.rc, where mark.rc declares 1 ICON "metis-mark.ico".
        let mut hash = moirai_crypto::Sha256::new();
        hash.update(&original);
        assert_eq!(
            crate::build::hex(&hash.finalize()),
            "03d5a8296d0858c357abb6b9f7378f83eef268b7f92a26a4e91bdb66950c8452"
        );
        let start = usize::try_from(u32::from_le_bytes(
            reversed[18..22].try_into().expect("offset"),
        ))
        .expect("addressable icon");
        let last_image = &PROJECT_MARK[start..];
        assert_eq!(&reordered[64..64 + last_image.len()], last_image);
        assert_ne!(original, reordered);
        assert!(super::encode(&reversed[..start]).is_err());
    }

    #[test]
    fn rejects_undecodable_pixels_even_with_valid_chunk_checksums() {
        let _trace = tracing::subscriber::set_default(
            tracing_subscriber::fmt()
                .with_test_writer()
                .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
                .finish(),
        );
        let _test = tracing::info_span!("image_decode").entered();
        let damaged = tracing::info_span!("arrange").in_scope(|| {
            let mut bytes = PROJECT_MARK.to_vec();
            let tag = bytes.windows(4).position(|s| s == b"IDAT").expect("IDAT");
            let len = super::big_endian(&bytes[tag - 4..tag]).expect("chunk size");
            let end = tag + 4 + usize::try_from(len).expect("addressable chunk");
            bytes[tag + 4] = 0; // Illegal zlib compression method.
            let checksum = metis_core::crc32(&bytes[tag..end]);
            bytes[end..end + 4].copy_from_slice(&checksum.to_be_bytes());
            bytes
        });
        let result = tracing::info_span!("act").in_scope(|| super::encode(&damaged));
        let _assert = tracing::info_span!("assert").entered();
        assert!(result.is_err(), "unreadable icon admitted for linking");
    }

    #[test]
    fn validates_project_mark() {
        validate(PROJECT_MARK).expect("generated project icon");
    }

    #[test]
    fn rejects_truncated_magic_and_dimension_mutations() {
        assert!(validate(&PROJECT_MARK[..5]).is_err());

        let mut invalid_type = PROJECT_MARK.to_vec();
        invalid_type[2] = 2;
        assert!(validate(&invalid_type).is_err());

        let mut invalid_dimension = PROJECT_MARK.to_vec();
        let payload_offset = usize::try_from(u32::from_le_bytes([
            invalid_dimension[18],
            invalid_dimension[19],
            invalid_dimension[20],
            invalid_dimension[21],
        ]))
        .expect("fixture offset fits host usize");
        invalid_dimension[6] = invalid_dimension[6].saturating_add(1);
        assert!(validate(&invalid_dimension).is_err());
        assert_eq!(
            &invalid_dimension[payload_offset..payload_offset + 8],
            PNG_SIGNATURE
        );

        let mut invalid_crc = PROJECT_MARK.to_vec();
        invalid_crc[payload_offset + 29] ^= 1;
        assert!(validate(&invalid_crc).is_err());
    }
}
