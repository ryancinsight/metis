//! Bounded decoding of an optional binary payload in a trusted offline page.

use std::io;

fn decode(encoded: &str, limit: usize) -> io::Result<Vec<u8>> {
    let bytes = encoded.as_bytes();
    if !bytes.len().is_multiple_of(4) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid embedded base64 length",
        ));
    }
    let padding = usize::from(bytes.ends_with(b"=")) + usize::from(bytes.ends_with(b"=="));
    let length = (bytes.len() / 4)
        .checked_mul(3)
        .and_then(|size| size.checked_sub(padding))
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid embedded length"))?;
    if length > limit {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "embedded data exceeds byte budget",
        ));
    }
    let decoded = moirai_crypto::base64_decode(bytes)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid embedded base64"))?;
    if decoded.len() != length {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "embedded byte length differs",
        ));
    }
    Ok(decoded)
}

/// Take the optional byte payload emitted by the Métis offline packager.
///
/// The caller owns format validation and the budget for its decoded model.
/// This function bounds the binary allocation before decoding, using the
/// existing Moirai Base64 codec. The DOM provider must first copy the
/// encoded text; this API is intended for an explicitly trusted offline
/// build document, not arbitrary untrusted markup.
///
/// After a successful take, the payload node is marked consumed and its
/// encoded text is cleared. A missing or previously consumed payload
/// returns `Ok(None)`; an empty present payload returns an empty vector.
///
/// # Errors
/// Returns an I/O error for invalid DOM metadata, malformed encoding,
/// a decoded byte count exceeding the supplied limit, or DOM update failure.
#[cfg(target_arch = "wasm32")]
pub fn take_offline_data(limit: usize) -> io::Result<Option<Vec<u8>>> {
    use moirai_pal::wasm::WebDocument;

    let document = WebDocument::current()?;
    let Some(element) = document.get_element_by_id("metis-offline-data") else {
        return Ok(None);
    };
    if element.attribute("data-metis-consumed").as_deref() == Some("true") {
        return Ok(None);
    }
    if element.attribute("type").as_deref() != Some("application/octet-stream") {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid offline data node",
        ));
    }
    let encoded = element
        .text_content()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "missing offline data text"))?;
    let decoded = decode(&encoded, limit)?;
    element.set_attribute("data-metis-consumed", "true")?;
    element.set_text("");
    Ok(Some(decoded))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_padding_boundaries_are_admitted_at_the_exact_decoded_limit() {
        for count in 0..=8 {
            let expected = vec![0xff; count];
            let encoded = moirai_crypto::base64_encode(&expected);
            assert_eq!(decode(&encoded, count).expect("exact budget"), expected);
            if count > 0 {
                assert!(decode(&encoded, count - 1).is_err());
            }
        }
    }

    #[test]
    fn malformed_text_is_not_a_payload() {
        for malformed in ["A", "AAA", "====", "AA=A", "AAAA\n", "éé", "<script>"] {
            assert!(decode(malformed, 1024).is_err(), "{malformed}");
        }
    }
}
