//! Bounded in-memory request ledger with canonical hash chaining.
//!
//! This ledger retains the last 1024 calls and a predecessor checkpoint. The
//! in-process ring is diagnostic memory; native deployments that need restart
//! recovery attach [`FileAuditStore`], which authenticates bounded snapshots.
//! The local store is not an independent trust anchor against a host that can
//! rewrite both slots or read the checkpoint key.

use metis_core::error::{ErrorCode, MetisError, Result};
use metis_ipc::server::{FailureContext, RequestIdentity};
use moirai_crypto::{constant_time_eq_32, sha256};
use std::collections::VecDeque;

#[cfg(not(target_arch = "wasm32"))]
mod persistence;
#[cfg(not(target_arch = "wasm32"))]
pub use persistence::{AuditCheckpointKey, FileAuditStore, MAX_SNAPSHOT_BYTES};

/// Maximum retained calls; fixed-size entries bound resident audit storage.
pub const AUDIT_CAPACITY: usize = 1024;

const AUDIT_HASH_CAPACITY: usize = 91;
const _: () = assert!(
    13 + 8 + 8 + 16 + 1 + 10 + 1 + 2 + 32 == AUDIT_HASH_CAPACITY,
    "audit hash preimage fits on the stack"
);

#[derive(Clone, Copy)]
pub(super) struct EncodedEvent {
    pub(super) tag: u8,
    pub(super) payload: [u8; 10],
    pub(super) len: usize,
}

fn identity_event(tag: u8, identity: RequestIdentity) -> EncodedEvent {
    let mut payload = [0_u8; 10];
    payload[..2].copy_from_slice(&(identity.message_type as u16).to_be_bytes());
    payload[2..10].copy_from_slice(&identity.sequence.to_be_bytes());
    EncodedEvent {
        tag,
        payload,
        len: 10,
    }
}

pub(super) fn encode_event_descriptor(event: AuditEvent) -> EncodedEvent {
    match event {
        AuditEvent::Processed(identity) => identity_event(0, identity),
        AuditEvent::Failure(FailureContext::Receive) => EncodedEvent {
            tag: 1,
            payload: [0; 10],
            len: 0,
        },
        AuditEvent::Failure(FailureContext::Request(identity)) => identity_event(2, identity),
        AuditEvent::Failure(FailureContext::Handler(identity)) => identity_event(3, identity),
        AuditEvent::Failure(FailureContext::Response(identity)) => identity_event(4, identity),
        AuditEvent::Failure(FailureContext::Event(event_id)) => {
            let mut payload = [0_u8; 10];
            payload[..8].copy_from_slice(&event_id.get().to_be_bytes());
            EncodedEvent {
                tag: 5,
                payload,
                len: 8,
            }
        }
        AuditEvent::Failure(_) => EncodedEvent {
            tag: 255,
            payload: [0; 10],
            len: 0,
        },
    }
}

fn genesis_hash() -> [u8; 32] {
    sha256(b"METIS-AUDIT-GENESIS-2")
}

/// Application processing and transport failures have distinct audit meanings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditEvent {
    /// A handler processed the request, either accepting or rejecting it.
    Processed(RequestIdentity),
    /// Processing was prevented, aborted, or its response could not be sent.
    Failure(FailureContext),
}

/// Immutable externally visible outcome of processing or transport activity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditRecord {
    /// Monotonically increasing ledger identifier.
    pub sequence_id: u64,
    /// Last trusted UTC milliseconds; zero when no clock reading is available.
    pub timestamp_millis: u64,
    /// Session principal, or zero before a session exists.
    pub actor_id: [u8; 16],
    /// Processing stage and request identity when the server knows it.
    pub event: AuditEvent,
    /// None denotes completed processing; Some names the rejected invariant.
    pub outcome: Option<ErrorCode>,
    /// Digest immediately preceding this record.
    pub prev_hash: [u8; 32],
    /// Digest of the domain tag and every preceding field in canonical order.
    pub record_hash: [u8; 32],
}

impl AuditRecord {
    fn compute_hash(&self) -> [u8; 32] {
        let mut bytes = [0_u8; AUDIT_HASH_CAPACITY];
        let mut len = 0;
        let mut push = |slice: &[u8]| {
            bytes[len..len + slice.len()].copy_from_slice(slice);
            len += slice.len();
        };
        push(b"METIS-AUDIT-2");
        push(&self.sequence_id.to_be_bytes());
        push(&self.timestamp_millis.to_be_bytes());
        push(&self.actor_id);
        let descriptor = encode_event_descriptor(self.event);
        push(&[descriptor.tag]);
        push(&descriptor.payload[..descriptor.len]);
        push(&[u8::from(self.outcome.is_some())]);
        push(&self.outcome.map_or(0, |code| code as u16).to_be_bytes());
        push(&self.prev_hash);
        sha256(&bytes[..len])
    }
}

/// Saved state needed to undo one appended record without cloning the ring.
pub(crate) struct AppendUndo {
    checkpoint: [u8; 32],
    checkpoint_sequence: u64,
    last_hash: [u8; 32],
    next_sequence: u64,
    evicted: Option<AuditRecord>,
}

/// Ring of recent calls with an eviction checkpoint and continuous sequence.
#[derive(Debug, Clone)]
pub struct AuditLedger {
    records: VecDeque<AuditRecord>,
    checkpoint: [u8; 32],
    checkpoint_sequence: u64,
    last_hash: [u8; 32],
    next_sequence: u64,
}

impl Default for AuditLedger {
    fn default() -> Self {
        Self::new()
    }
}

impl AuditLedger {
    /// Starts an empty ledger under the versioned genesis digest.
    #[must_use]
    pub fn new() -> Self {
        let genesis = genesis_hash();
        Self {
            records: VecDeque::with_capacity(AUDIT_CAPACITY),
            checkpoint: genesis,
            checkpoint_sequence: 0,
            last_hash: genesis,
            next_sequence: 1,
        }
    }

    pub(crate) const fn next_sequence(&self) -> u64 {
        self.next_sequence
    }

    pub(crate) fn record(
        &mut self,
        timestamp_millis: u64,
        actor_id: [u8; 16],
        event: AuditEvent,
        outcome: Option<ErrorCode>,
    ) -> Result<()> {
        self.record_reversible(timestamp_millis, actor_id, event, outcome)
            .map(|_| ())
    }

    pub(crate) fn record_reversible(
        &mut self,
        timestamp_millis: u64,
        actor_id: [u8; 16],
        event: AuditEvent,
        outcome: Option<ErrorCode>,
    ) -> Result<AppendUndo> {
        let sequence_id = self.next_sequence;
        let next = sequence_id.checked_add(1).ok_or_else(|| {
            MetisError::new(
                ErrorCode::ClinicalInterlockBlocked,
                "Audit sequence exhausted",
                "REQ-METIS-AUDIT-001",
            )
        })?;
        let mut entry = AuditRecord {
            sequence_id,
            timestamp_millis,
            actor_id,
            event,
            outcome,
            prev_hash: self.last_hash,
            record_hash: [0; 32],
        };
        entry.record_hash = entry.compute_hash();
        let undo = AppendUndo {
            checkpoint: self.checkpoint,
            checkpoint_sequence: self.checkpoint_sequence,
            last_hash: self.last_hash,
            next_sequence: self.next_sequence,
            evicted: (self.records.len() == AUDIT_CAPACITY)
                .then(|| self.records.pop_front().expect("invariant: ring is full")),
        };
        if let Some(evicted) = &undo.evicted {
            self.checkpoint = evicted.record_hash;
            self.checkpoint_sequence = evicted.sequence_id;
        }
        self.last_hash = entry.record_hash;
        self.records.push_back(entry);
        self.next_sequence = next;
        Ok(undo)
    }

    pub(crate) fn rollback(&mut self, undo: AppendUndo) {
        let _ = self.records.pop_back();
        if let Some(evicted) = undo.evicted {
            self.records.push_front(evicted);
        }
        self.checkpoint = undo.checkpoint;
        self.checkpoint_sequence = undo.checkpoint_sequence;
        self.last_hash = undo.last_hash;
        self.next_sequence = undo.next_sequence;
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn record_persisted(
        &mut self,
        store: &mut FileAuditStore,
        timestamp_millis: u64,
        actor_id: [u8; 16],
        event: AuditEvent,
        outcome: Option<ErrorCode>,
    ) -> Result<()> {
        let undo = self.record_reversible(timestamp_millis, actor_id, event, outcome)?;
        store
            .persist_verified(self)
            .inspect_err(|_| self.rollback(undo))
    }

    /// Verifies only the newest entry and its link to the prior head.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn verify_tail(&self) -> Result<()> {
        let mismatch = || {
            MetisError::new(
                ErrorCode::ChecksumMismatch,
                "Retained audit record failed integrity verification",
                "REQ-METIS-AUDIT-001",
            )
        };
        let Some(back) = self.records.back() else {
            return if self.checkpoint_sequence == 0
                && constant_time_eq_32(&self.checkpoint, &self.last_hash)
            {
                Ok(())
            } else {
                Err(mismatch())
            };
        };
        let (expected_prev, expected_seq) = if self.records.len() >= 2 {
            let prev = &self.records[self.records.len() - 2];
            (&prev.record_hash, prev.sequence_id)
        } else {
            (&self.checkpoint, self.checkpoint_sequence)
        };
        if expected_seq.checked_add(1) != Some(back.sequence_id)
            || back.sequence_id.checked_add(1) != Some(self.next_sequence)
            || !constant_time_eq_32(expected_prev, &back.prev_hash)
            || !constant_time_eq_32(&back.compute_hash(), &back.record_hash)
            || !constant_time_eq_32(&back.record_hash, &self.last_hash)
        {
            return Err(mismatch());
        }
        Ok(())
    }

    /// Verifies retained ordering, field digests, and the final chain head.
    ///
    /// # Errors
    /// Returns a checksum error if a retained field, sequence, or head diverges.
    pub fn verify_chain(&self) -> Result<()> {
        let mut previous = self.checkpoint;
        let mut sequence = self.checkpoint_sequence;
        for entry in &self.records {
            let next = sequence.checked_add(1);
            if next != Some(entry.sequence_id)
                || !constant_time_eq_32(&previous, &entry.prev_hash)
                || !constant_time_eq_32(&entry.compute_hash(), &entry.record_hash)
            {
                return Err(MetisError::new(
                    ErrorCode::ChecksumMismatch,
                    "Retained audit record failed integrity verification",
                    "REQ-METIS-AUDIT-001",
                ));
            }
            sequence = entry.sequence_id;
            previous = entry.record_hash;
        }
        if !constant_time_eq_32(&previous, &self.last_hash) {
            return Err(MetisError::new(
                ErrorCode::ChecksumMismatch,
                "Audit head differs from retained chain",
                "REQ-METIS-AUDIT-001",
            ));
        }
        Ok(())
    }

    /// Retained calls in chronological ledger order; mutation stays private.
    #[must_use]
    pub const fn records(&self) -> &VecDeque<AuditRecord> {
        &self.records
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use metis_core::protocol::{EventId, MessageType};

    #[test]
    fn eviction_preserves_sequence_and_detects_field_changes() {
        let mut ledger = AuditLedger::new();
        for sequence in 1..=1025 {
            ledger
                .record(
                    1000,
                    [1; 16],
                    AuditEvent::Processed(RequestIdentity {
                        message_type: MessageType::HeartbeatReq,
                        sequence,
                    }),
                    None,
                )
                .expect("record");
        }
        assert_eq!(ledger.records.len(), AUDIT_CAPACITY);
        assert_eq!(ledger.records.front().expect("front").sequence_id, 2);
        assert_eq!(ledger.records.back().expect("back").sequence_id, 1025);
        assert_eq!(ledger.verify_chain(), Ok(()));
        let identity = RequestIdentity {
            message_type: MessageType::HeartbeatReq,
            sequence: 2,
        };
        for context in [
            FailureContext::Receive,
            FailureContext::Request(identity),
            FailureContext::Handler(identity),
            FailureContext::Response(identity),
            FailureContext::Event(EventId::try_from(7).expect("nonzero event id")),
        ] {
            let mut altered = ledger.clone();
            altered.records.front_mut().expect("front").event = AuditEvent::Failure(context);
            assert_eq!(
                altered.verify_chain().expect_err("stage tamper").code,
                ErrorCode::ChecksumMismatch
            );
        }
        ledger.records.front_mut().expect("front").outcome = Some(ErrorCode::Timeout);
        assert_eq!(
            ledger.verify_chain().expect_err("tamper").code,
            ErrorCode::ChecksumMismatch
        );
    }
}
