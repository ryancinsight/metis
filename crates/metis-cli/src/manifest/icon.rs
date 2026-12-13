//! Bounded PNG-in-ICO validation for native application shell branding.
//!
//! Verify the chunk envelope and decode each bounded image before passing
//! unchanged PNG bytes to the Windows linker and installer.
use crate::Result;
use crate::manifest;
use std::path::Path;

use super::ICON_LIMIT;

mod resource;
const PNG_SIGNATURE: &[u8; 8] = b"\x89PNG\r\n\x1a\n";

/// Take one snapshot before Cargo runs. Both linker and installer use it.
pub(crate) fn source(root: &Path, relative_path: Option<&str>) -> Result<(Vec<u8>, Vec<u8>)> {
    let bytes = match relative_path {
        Some(relative) => read(&manifest::source(root, relative)?)?,
        None => crate::branding::WINDOWS.to_vec(),
    };
    let resources = encode(&bytes)?;
    Ok((bytes, resources))
}

#[cfg(windows)]
pub(crate) fn validate_file(path: &Path) -> Result<()> {
    validate(&read(path)?)?;
    Ok(())
}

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
        // Check IHDR before allocating a decoded grid. ICO bounds the
        // dimensions to 256 per axis, hence at most 256² RGBA pixels.
        if payload.get(..8) != Some(PNG_SIGNATURE.as_slice())
            || payload.get(12..16) != Some(b"IHDR".as_slice())
        {
            return Err("ICO entries must contain PNG images".into());
        }
        let (Some(w), Some(h)) = (payload.get(16..20), payload.get(20..24)) else {
            return Err("truncated icon dimensions".into());
        };
        if (big_endian(w)?, big_endian(h)?) != (width, height) {
            return Err("ICO entry dimensions differ from its PNG image".into());
        }
        // ADR 0029 owns chunk CRCs, exact zlib termination, scanline
        // extent, supported metadata and complete static PNG decoding.
        let image = metis_ui_lang::RasterImage::decode(payload)?;
        if (image.width(), image.height()) != (width, height) {
            return Err("decoded dimensions differ from the ICO entry".into());
        }
    }
    Ok(directory)
}

fn dimension(value: u8) -> u32 {
    if value == 0 { 256 } else { u32::from(value) }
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
    fn omitted_icon_uses_the_mark_but_explicit_artwork_is_authoritative() {
        let _trace = tracing::subscriber::set_default(
            tracing_subscriber::fmt()
                .with_test_writer()
                .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
                .finish(),
        );
        let _case = tracing::info_span!("icon_selection").entered();
        let (root, custom) = tracing::info_span!("arrange").in_scope(|| {
            let root = std::env::temp_dir().join(format!("metis-override-{}", std::process::id()));
            std::fs::create_dir(&root).expect("isolated project");
            let mut custom = PROJECT_MARK.to_vec();
            for byte in 0..16 {
                custom.swap(6 + byte, 6 + 6 * 16 + byte);
            }
            std::fs::write(root.join("brand.ico"), &custom).expect("override");
            std::fs::write(root.join("invalid.ico"), b"bad").expect("invalid icon");
            (root, custom)
        });
        let (default, supplied, invalid, missing) = tracing::info_span!("act").in_scope(|| {
            (
                super::source(&root, None).expect("implicit icon"),
                super::source(&root, Some("brand.ico")).expect("override"),
                super::source(&root, Some("invalid.ico")).expect_err("invalid override"),
                super::source(&root, Some("absent.ico")).expect_err("missing override"),
            )
        });
        let _assert = tracing::info_span!("assert").entered();
        std::fs::remove_dir_all(root).expect("remove isolated project");
        assert_eq!(default.0, PROJECT_MARK);
        assert_eq!(
            default.1,
            super::encode(PROJECT_MARK).expect("reference stream")
        );
        assert_eq!(supplied.0, custom);
        assert_eq!(supplied.1, super::encode(&custom).expect("custom stream"));
        assert_ne!(default.1, supplied.1);
        assert_eq!(invalid.to_string(), "ICO header is truncated");
        assert_eq!(
            missing
                .downcast_ref::<std::io::Error>()
                .expect("input IO error")
                .kind(),
            std::io::ErrorKind::NotFound
        );
    }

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
        let error = super::encode(&reversed[..start]).expect_err("missing final payload");
        assert_eq!(error.to_string(), "ICO image range is outside the file");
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
        let cases = tracing::info_span!("arrange").in_scope(|| {
            let mut damaged = PROJECT_MARK.to_vec();
            let tag = damaged.windows(4).position(|s| s == b"IDAT").expect("IDAT");
            let len = super::big_endian(&damaged[tag - 4..tag]).expect("chunk size");
            let end = tag + 4 + usize::try_from(len).expect("addressable chunk");
            damaged[tag + 4] = 0; // Illegal zlib compression method.
            let checksum = metis_core::crc32(&damaged[tag..end]);
            damaged[end..end + 4].copy_from_slice(&checksum.to_be_bytes());

            // Shorten only the first PNG by its four-byte Adler trailer.
            // Leave the next entry at its original offset, with a four-byte gap.
            let mut truncated = PROJECT_MARK.to_vec();
            let size = u32::from_le_bytes(truncated[14..18].try_into().expect("image length"));
            truncated[14..18].copy_from_slice(&(size - 4).to_le_bytes());
            truncated[tag - 4..tag].copy_from_slice(&(len - 4).to_be_bytes());
            let checksum = metis_core::crc32(&truncated[tag..end - 4]);
            truncated[end - 4..end].copy_from_slice(&checksum.to_be_bytes());
            truncated.copy_within(end + 4..end + 16, end); // IEND
            [damaged, truncated]
        });
        for input in cases {
            let result = tracing::info_span!("act").in_scope(|| super::encode(&input));
            let _assert = tracing::info_span!("assert").entered();
            let error = result.expect_err("undecodable PNG");
            let asset = error
                .downcast_ref::<metis_ui_lang::asset::AssetError>()
                .expect("error originated in the shared image decoder");
            assert_eq!(
                asset.kind(),
                metis_ui_lang::asset::AssetErrorKind::Malformed
            );
        }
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
