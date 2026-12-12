//! Exact UTF-8 limits through the public clipboard, invocation and frame codecs.
use metis_core::capability::{CapabilityScope, CapabilityToken};
use metis_core::error::ErrorCode;
use metis_core::protocol::{
    ClipboardWritePayload, ClipboardWriteResponse, FrameHeader, HEADER_SIZE,
    MAX_CLIPBOARD_WRITE_BYTES, MAX_PAYLOAD_SIZE, MessageType, PluginInvocationPayload, build_frame,
};

// Wire v1 uses 84 token bytes, two two-byte name lengths, the two UTF-8
// identifiers and two four-byte lengths (body and text).
const LIMIT: usize = 65_536 - (84 + 2 + 2 + 9 + 5 + 4 + 4);

fn trace() -> tracing::subscriber::DefaultGuard {
    tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    )
}

#[test]
fn every_boundary_write_fits_one_real_invocation() {
    let _trace = trace();
    let _test = tracing::info_span!("clipboard_frame").entered();
    for n in [1, LIMIT - 1, LIMIT] {
        let arrange = tracing::info_span!("arrange", n).entered();
        let text = "é".repeat(n / 2) + &"x".repeat(n % 2);
        let token =
            CapabilityToken::issue(1, [7; 16], CapabilityScope::CLIPBOARD, 10, 60, 1, &[3; 32]);
        drop(arrange);

        let act = tracing::info_span!("act", n).entered();
        let request = ClipboardWritePayload::new(&text).expect("valid write");
        let body = request.encode().expect("request");
        let invocation = PluginInvocationPayload::new(token, "clipboard", "write", &body)
            .expect("bounded invocation");
        let mut frame = Vec::new();
        build_frame(
            MessageType::PluginInvokeReq,
            1,
            &invocation.encode().expect("envelope"),
            &mut frame,
        )
        .expect("fits the frame");
        let (header, payload) = frame
            .split_first_chunk::<HEADER_SIZE>()
            .expect("frame header");
        let header = FrameHeader::decode(header).expect("header");
        let received = PluginInvocationPayload::decode(payload).expect("invocation");
        let decoded = ClipboardWritePayload::decode(received.body()).expect("text");
        let bytes = u32::try_from(decoded.text().len()).expect("wire count");
        let response = ClipboardWriteResponse::new(bytes).expect("admitted count");
        drop(act);

        let _assert = tracing::info_span!("assert", n).entered();
        assert_eq!(decoded.text(), text);
        assert_eq!(received, invocation);
        assert_eq!(payload.len(), MAX_PAYLOAD_SIZE - (LIMIT - n));
        assert_eq!(
            usize::try_from(header.payload_len).expect("length"),
            payload.len()
        );
        assert_eq!(
            ClipboardWriteResponse::decode(&response.encode())
                .expect("count")
                .bytes(),
            bytes
        );
    }
    assert_eq!(MAX_CLIPBOARD_WRITE_BYTES, LIMIT);
}

#[test]
fn over_limit_text_fails_before_framing_and_on_receipt() {
    let _trace = trace();
    let _test = tracing::info_span!("clipboard_admission").entered();
    for n in [LIMIT + 1, 65_532, 65_533, 1 << 20] {
        let arrange = tracing::info_span!("arrange", n).entered();
        let text = "x".repeat(n - "界".len()) + "界";
        let bytes = u32::try_from(n).expect("wire count");
        let mut wire = bytes.to_be_bytes().to_vec();
        wire.extend_from_slice(text.as_bytes());
        drop(arrange);

        let act = tracing::info_span!("act", n).entered();
        let new = ClipboardWritePayload::new(&text);
        let incoming = ClipboardWritePayload::decode(&wire);
        let response = ClipboardWriteResponse::decode(&bytes.to_be_bytes());
        drop(act);

        let _assert = tracing::info_span!("assert", n).entered();
        let error = new.expect_err("oversized text must fail at construction");
        assert_eq!(error.code, ErrorCode::MalformedPayload);
        assert!(error.message.contains("Clipboard write text"));
        let received = incoming.expect_err("oversized bytes must fail on receipt");
        if wire.len() <= MAX_PAYLOAD_SIZE {
            assert_eq!(received, error);
        } else {
            assert_eq!(received.code, ErrorCode::PayloadTooLarge);
        }
        assert_eq!(
            response.expect_err("unattainable byte count").code,
            ErrorCode::MalformedPayload
        );
    }
}
