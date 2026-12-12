//! Device scale for the Windows `WebView2` browser process.
use metis_core::error::Result;
use metis_platform::DisplayScale;

pub(super) fn argument(dpi: u32) -> Result<Option<String>> {
    // The host leaves the browser default alone when its DPI probe
    // returns zero or when one CSS pixel occupies one device pixel.
    if dpi == 0 {
        return Ok(None);
    }
    let scale = DisplayScale::from_dpi(dpi)?;
    if scale == DisplayScale::ONE {
        return Ok(None);
    }
    // Preserve the four-place argument without rounding a second time.
    // Writing m = 1000q + r as q.rrr0 represents exactly m / 1000.
    let unit = DisplayScale::ONE.milli();
    let whole = scale.milli() / unit;
    let fraction = scale.milli() % unit;
    Ok(Some(format!(
        "--force-device-scale-factor={whole}.{fraction:03}0"
    )))
}

#[cfg(test)]
mod tests {
    use super::argument;
    use metis_core::error::ErrorCode;

    #[test]
    fn webview_scale_tracks_native_thousandths() {
        let _trace = tracing::subscriber::set_default(
            tracing_subscriber::fmt()
                .with_test_writer()
                .without_time()
                .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
                .finish(),
        );
        let _test = tracing::info_span!("webview_scale_tracks_native_thousandths").entered();
        // 1000/96 reduces to 125/12. DPI 96..=107 covers all twelve
        // remainders. 102/96 and 114/96 equal 1.0625 and 1.1875 exactly,
        // so ties must round up for both parities.
        let cases = tracing::info_span!("arrange").in_scope(|| {
            [
                (0, None),
                (1, Some("0.0100")),
                (95, Some("0.9900")),
                (96, None),
                (97, Some("1.0100")),
                (98, Some("1.0210")),
                (99, Some("1.0310")),
                (100, Some("1.0420")),
                (101, Some("1.0520")),
                (102, Some("1.0630")),
                (103, Some("1.0730")),
                (104, Some("1.0830")),
                (105, Some("1.0940")),
                (106, Some("1.1040")),
                (107, Some("1.1150")),
                (114, Some("1.1880")),
                (120, Some("1.2500")),
                (412_316_860, Some("4294967.2920")),
            ]
        });
        for (dpi, expected) in cases {
            let actual = tracing::info_span!("act", dpi).in_scope(|| argument(dpi));
            let _check = tracing::info_span!("assert", dpi).entered();
            assert_eq!(
                actual.expect("admitted DPI"),
                expected.map(|factor| format!("--force-device-scale-factor={factor}")),
                "DPI {dpi}"
            );
        }
        // The first unrepresentable rounded milli value has
        // 1000*dpi + 48 >= 96 * 2^32.
        for dpi in [412_316_861, u32::MAX] {
            let actual = tracing::info_span!("act", dpi).in_scope(|| argument(dpi));
            let _check = tracing::info_span!("assert", dpi).entered();
            assert_eq!(
                actual.expect_err("scale overflow").code,
                ErrorCode::InvalidWindow
            );
        }
    }
}
