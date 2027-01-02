//! Heap allocation guard for audit record hashing and chain verification.

use metis_backend::BackendService;
use metis_backend::audit::AUDIT_CAPACITY;
use metis_backend::clinical::SafetyEnvelope;
use metis_core::error::ErrorCode;
use metis_core::protocol::{EventId, MessageType};
use metis_ipc::IpcHandler;
use metis_ipc::server::{FailureContext, RequestIdentity};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local! {
    /// Whether this thread is recording allocations; other test threads never are.
    static RECORDING: Cell<bool> = const { Cell::new(false) };
    /// Allocation requests recorded on this thread.
    static COUNT: Cell<usize> = const { Cell::new(0) };
}

fn record() {
    if RECORDING.try_with(Cell::get) != Ok(true) {
        return;
    }
    COUNT.set(COUNT.get() + 1);
}

struct CountingAllocator;

#[expect(
    unsafe_code,
    reason = "A global allocator must implement the unsafe allocator contract; every method forwards its arguments unchanged to the system allocator"
)]
// SAFETY: each method forwards to `System` with the caller's layout and
// pointer, so the `GlobalAlloc` contract holds exactly as it does for `System`.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        record();
        // SAFETY: the caller upholds the `GlobalAlloc::alloc` contract for `layout`.
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        record();
        // SAFETY: the caller upholds the `GlobalAlloc::alloc_zeroed` contract for `layout`.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: the caller passes a pointer this allocator returned for `layout`.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        record();
        // SAFETY: the caller upholds the `GlobalAlloc::realloc` contract for the
        // pointer, its layout and the new size.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

#[test]
fn compute_hash_and_verify_chain_do_not_allocate() {
    let mut service = BackendService::new([0; 32], SafetyEnvelope::default());
    let total = u64::try_from(AUDIT_CAPACITY).expect("capacity fits u64");
    for sequence in 1..=total {
        let identity = RequestIdentity {
            message_type: MessageType::HeartbeatReq,
            sequence,
        };
        let context = match sequence % 3 {
            0 => FailureContext::Receive,
            1 => FailureContext::Request(identity),
            _ => FailureContext::Event(EventId::try_from(sequence).expect("nonzero event id")),
        };
        service
            .handle_failure(context, ErrorCode::Timeout)
            .expect("record failure");
    }
    assert_eq!(service.ledger().records().len(), AUDIT_CAPACITY);

    COUNT.set(0);
    RECORDING.set(true);
    let result = service.ledger().verify_chain();
    RECORDING.set(false);
    assert_eq!(result, Ok(()));
    assert_eq!(
        COUNT.get(),
        0,
        "compute_hash/verify_chain must not allocate"
    );
}
