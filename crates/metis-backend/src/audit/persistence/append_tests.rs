use super::{SLOT_NAMES, decode_snapshot, encode_record, encode_snapshot};
use crate::audit::{
    AUDIT_CAPACITY, AuditCheckpointKey, AuditEvent, AuditLedger, AuditRecord, FileAuditStore,
    encode_event_descriptor,
};
use crate::clinical::SafetyEnvelope;
use metis_core::error::ErrorCode;
use metis_core::protocol::{EventId, MessageType};
use metis_ipc::IpcHandler;
use metis_ipc::server::{FailureContext, RequestIdentity};
use moirai_crypto::sha256;
use std::fs;

use super::tests::{KEY, temporary_directory};

#[test]
fn shared_event_descriptor_matches_legacy_hash_and_wire_bytes() {
    let identity = RequestIdentity {
        message_type: MessageType::ClinicalCalcReq,
        sequence: 0x0102_0304_0506_0708,
    };
    let event_id = EventId::try_from(0x1122_3344_5566_7788).expect("nonzero");
    let cases = [
        (AuditEvent::Processed(identity), 0_u8, 10_usize),
        (AuditEvent::Failure(FailureContext::Receive), 1, 0),
        (
            AuditEvent::Failure(FailureContext::Request(identity)),
            2,
            10,
        ),
        (
            AuditEvent::Failure(FailureContext::Handler(identity)),
            3,
            10,
        ),
        (
            AuditEvent::Failure(FailureContext::Response(identity)),
            4,
            10,
        ),
        (AuditEvent::Failure(FailureContext::Event(event_id)), 5, 8),
    ];
    for (event, expected_tag, expected_len) in cases {
        let descriptor = encode_event_descriptor(event);
        assert_eq!(descriptor.tag, expected_tag);
        assert_eq!(descriptor.len, expected_len);
        let mut preimage = Vec::new();
        preimage.extend_from_slice(b"METIS-AUDIT-2");
        preimage.extend_from_slice(&9_u64.to_be_bytes());
        preimage.extend_from_slice(&123_u64.to_be_bytes());
        preimage.extend_from_slice(&[0xaa; 16]);
        preimage.push(expected_tag);
        preimage.extend_from_slice(&descriptor.payload[..expected_len]);
        preimage.push(1);
        preimage.extend_from_slice(&(ErrorCode::Timeout as u16).to_be_bytes());
        preimage.extend_from_slice(&[0xbb; 32]);
        let record = AuditRecord {
            sequence_id: 9,
            timestamp_millis: 123,
            actor_id: [0xaa; 16],
            event,
            outcome: Some(ErrorCode::Timeout),
            prev_hash: [0xbb; 32],
            record_hash: [0; 32],
        };
        assert_eq!(record.compute_hash(), sha256(&preimage));
        let mut wire = Vec::new();
        encode_record(&record, &mut wire).expect("encode record");
        assert_eq!(wire[32], expected_tag);
        assert_eq!(&wire[33..43], &descriptor.payload);
        assert!(wire[33 + expected_len..43].iter().all(|byte| *byte == 0));
    }
}

#[test]
fn failed_persist_rolls_back_full_ring_and_public_persist_checks_all() {
    let directory = temporary_directory();
    let mut seed = AuditLedger::new();
    for _ in 0..AUDIT_CAPACITY {
        seed.record(
            10,
            [1; 16],
            AuditEvent::Failure(FailureContext::Receive),
            Some(ErrorCode::Timeout),
        )
        .expect("seed ring");
    }
    let mut initial_store = FileAuditStore::open(&directory, KEY.clone()).expect("open");
    initial_store.persist(&seed).expect("persist full ring");
    drop(initial_store);

    let store = FileAuditStore::open(&directory, KEY.clone()).expect("reopen");
    let mut service = crate::BackendService::with_persistent_audit(
        [7; 32],
        SafetyEnvelope::default(),
        crate::service::SystemClock::default(),
        store,
    )
    .expect("service");
    assert_eq!(service.ledger().records().len(), AUDIT_CAPACITY);
    let snapshot_before = service.ledger().records().clone();
    let next_before = service.ledger().next_sequence();

    // Generation 1 wrote slot 0, so slot 1 is the next inactive slot to overwrite.
    let blocked = directory.join(SLOT_NAMES[1]);
    fs::create_dir(&blocked).expect("block slot 1 with directory");
    let error = service
        .handle_failure(FailureContext::Receive, ErrorCode::TransportBroken)
        .expect_err("persist failure must propagate");
    assert_eq!(error.code, ErrorCode::IoError);
    assert_eq!(service.ledger().records(), &snapshot_before);
    assert_eq!(service.ledger().next_sequence(), next_before);
    assert_eq!(service.ledger().verify_chain(), Ok(()));

    fs::remove_dir(&blocked).expect("unblock slot 1");
    let mut reopened = FileAuditStore::open(&directory, KEY.clone()).expect("reopen");
    let mut tampered = service.ledger().clone();
    tampered.records[0].timestamp_millis ^= 1;
    assert_eq!(
        reopened
            .persist(&tampered)
            .expect_err("public persist checks full chain")
            .code,
        ErrorCode::ChecksumMismatch
    );
    let mut tail_tampered = AuditLedger::new();
    tail_tampered
        .record(
            1,
            [0; 16],
            AuditEvent::Failure(FailureContext::Receive),
            None,
        )
        .expect("record");
    tail_tampered.records[0].timestamp_millis ^= 1;
    assert_eq!(
        reopened
            .persist_verified(&tail_tampered)
            .expect_err("tail check catches tampered tail")
            .code,
        ErrorCode::ChecksumMismatch
    );
    let bytes = encode_snapshot(service.ledger(), 1, &AuditCheckpointKey::new([0x5a; 32]))
        .expect("encode snapshot");
    let decoded = decode_snapshot(&bytes, &KEY).expect("decode snapshot");
    assert_eq!(decoded.generation, 1);
    assert_eq!(decoded.ledger.records(), service.ledger().records());
    fs::remove_dir_all(directory).expect("cleanup");
}
