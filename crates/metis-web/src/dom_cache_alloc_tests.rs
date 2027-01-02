use super::{DOCUMENT_BODY_TARGET, DomWriteCache};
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
fn repeated_attribute_cache_hits_do_not_allocate() {
    let mut cache = DomWriteCache::default();
    assert!(cache.write_attribute("metis-form", "aria-busy", "false"));
    assert!(cache.write_attribute("metis-form", "data-other", "false"));
    assert!(cache.write_attribute(DOCUMENT_BODY_TARGET, "data-metis-theme", "light"));

    COUNT.set(0);
    RECORDING.set(true);
    let hits = [
        cache.write_attribute("metis-form", "aria-busy", "false"),
        cache.write_attribute("metis-form", "data-other", "false"),
        cache.write_attribute(DOCUMENT_BODY_TARGET, "data-metis-theme", "light"),
        cache.write_attribute("metis-form", "aria-busy", "false"),
    ];
    RECORDING.set(false);

    assert_eq!(hits, [false, false, false, false]);
    assert_eq!(COUNT.get(), 0, "cache hits must not allocate on the heap");
}
