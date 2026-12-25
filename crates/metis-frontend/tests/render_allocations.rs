//! Heap requests of a render whose state has not changed.
//!
//! A host renders on every event, and most events change nothing the form
//! shows. Such a render keeps every document string, the semantic
//! projection and the layout scratch it already holds; the only request left
//! is the new display list's command storage.

use metis_frontend::{FocusDirection, FrontendApp, InfusionInputs};
use metis_ipc::MemoryTransport;
use metis_ui_lang::DisplayCommand;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

/// Captured numbers shared by these tests.
const INPUTS: InfusionInputs = InfusionInputs {
    weight_kg: 72.5,
    concentration_mg_ml: 4.0,
    target_dose_mcg_kg_min: 0.5,
};

/// Most requests one test records; a render beyond it fails the test.
const RECORDED: usize = 512;

thread_local! {
    /// Whether this thread is recording; other test threads never are.
    static RECORDING: Cell<bool> = const { Cell::new(false) };
    /// Requests recorded on this thread.
    static COUNT: Cell<usize> = const { Cell::new(0) };
    /// Byte size of each recorded request, in request order.
    static SIZES: Cell<[usize; RECORDED]> = const { Cell::new([0; RECORDED]) };
}

fn record(bytes: usize) {
    // `try_with` because the allocator also serves thread teardown, after
    // these slots are destroyed; a destroyed slot is not recording.
    if RECORDING.try_with(Cell::get) != Ok(true) {
        return;
    }
    let index = COUNT.get();
    if index < RECORDED {
        SIZES.with(|sizes| {
            let mut all = sizes.get();
            all[index] = bytes;
            sizes.set(all);
        });
    }
    COUNT.set(index + 1);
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
        record(layout.size());
        // SAFETY: the caller upholds the `GlobalAlloc::alloc` contract for `layout`.
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        record(layout.size());
        // SAFETY: the caller upholds the `GlobalAlloc::alloc_zeroed` contract for `layout`.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: the caller passes a pointer this allocator returned for `layout`.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        record(new_size);
        // SAFETY: the caller upholds the `GlobalAlloc::realloc` contract for the
        // pointer, its layout and the new size.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

/// Byte sizes of the heap requests `render` makes, in request order.
fn render_requests(app: &mut FrontendApp<MemoryTransport>) -> Vec<usize> {
    COUNT.set(0);
    RECORDING.set(true);
    let rendered = app.render();
    RECORDING.set(false);
    rendered.expect("invariant: the authored form renders");
    let count = COUNT.get();
    assert!(count <= RECORDED, "{count} requests overflow the record");
    SIZES.get()[..count].to_vec()
}

fn form() -> FrontendApp<MemoryTransport> {
    let (transport, _peer) = MemoryTransport::pair();
    FrontendApp::new(transport, 800, 600).expect("invariant: 800x600 is a valid form surface")
}

/// The one request an unchanged render may make: command storage holding
/// at least every command of the frame it painted.
fn assert_spine_only(requests: &[usize], commands: usize) {
    let command = size_of::<DisplayCommand>();
    assert_eq!(requests.len(), 1, "requests: {requests:?}");
    assert_eq!(requests[0] % command, 0, "requests: {requests:?}");
    assert!(requests[0] / command >= commands, "requests: {requests:?}");
}

/// Commands the form paints, counted from a fresh layout of its document.
fn command_count(app: &FrontendApp<MemoryTransport>, focus_ring: bool) -> usize {
    let viewport = metis_ui_lang::LayoutViewport::new(800, 600);
    let layout = metis_ui_lang::compute_layout(app.document(), viewport)
        .expect("invariant: the authored form lays out");
    layout.commands().len() + usize::from(focus_ring)
}

#[test]
fn an_unchanged_render_requests_only_the_display_list_storage() {
    let mut app = form();
    let commands = command_count(&app, false);
    assert_spine_only(&render_requests(&mut app), commands);
    // Steady state: a second unchanged render requests the same.
    assert_spine_only(&render_requests(&mut app), commands);
}

#[test]
fn an_unchanged_render_with_a_focus_ring_requests_only_the_display_list_storage() {
    let mut app = form();
    app.move_focus(FocusDirection::Forward)
        .expect("invariant: the authored form has focusable controls");
    assert!(app.focus_visible());
    let commands = command_count(&app, true);
    assert_spine_only(&render_requests(&mut app), commands);
}

/// A host with a clock asks for a tick after every batch. A form that declares
/// no transition has nothing to sample, so the tick must cost no memory and
/// request no repaint.
#[test]
fn a_tick_without_a_live_transition_requests_nothing() {
    let mut app = form();
    app.set_now(std::time::Duration::from_millis(50));
    assert_eq!(app.next_tick(), None);

    COUNT.set(0);
    RECORDING.set(true);
    let repainted = app.advance_transitions();
    RECORDING.set(false);

    assert!(!repainted);
    assert_eq!(COUNT.get(), 0, "a tick with no run must request no memory");
}

/// A one-character edit changes the patient label, the three ancestors whose
/// names aggregate it, and the frame. It must not request memory for the rest
/// of the form: before `METIS-MEM-RENDER-002` the same edit requested 358
/// requests, because the layout and the projection were both rebuilt whole.
#[test]
fn an_edit_requests_memory_for_what_it_changed() {
    let mut app = form();
    // Settle: the first edit after construction pays for the document's own
    // first projection, which is not what this measures.
    app.set_inputs("PT-9042-ALPHA", INPUTS)
        .expect("invariant: the authored form renders");
    app.render().expect("invariant: the authored form renders");

    COUNT.set(0);
    RECORDING.set(true);
    app.set_inputs("PT-9042-ALPHAX", INPUTS)
        .expect("invariant: the authored form renders");
    RECORDING.set(false);
    let edit = COUNT.get();

    // The rebuild this replaced, measured the same way: a layout and a
    // projection of the whole document.
    COUNT.set(0);
    RECORDING.set(true);
    let viewport = metis_ui_lang::LayoutViewport::new(800, 600);
    let layout = metis_ui_lang::compute_layout(app.document(), viewport);
    let semantics = metis_ui_lang::SemanticTree::from_document(app.document());
    RECORDING.set(false);
    layout.expect("invariant: the authored form lays out");
    semantics.expect("invariant: the authored form projects");
    let rebuild = COUNT.get();

    assert!(
        edit * 4 <= rebuild,
        "a one-character edit requested {edit} of the {rebuild} a whole-document rebuild requests"
    );
    assert!(edit <= 48, "a one-character edit requested {edit} requests");
}

#[test]
fn stable_list_window_and_single_measurement_allocate_nothing() {
    use metis_frontend::list::Viewport;
    use tracing::info_span;
    let _trace = tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    );
    let _case = info_span!("keyed_list_allocations").entered();
    let mut list = info_span!("arrange").in_scope(|| {
        let mut list = Viewport::new(500);
        list.replace((0..100_000).map(|i| (i, 50)))
            .expect("fixture rows");
        list.scroll_to(1_000_000);
        list.frame(|&k| Ok::<_, ()>(k)).expect("ten entrants");
        list
    });
    for stride in [50, 51] {
        let (requests, projection) = info_span!("act", stride).in_scope(|| {
            COUNT.set(0);
            RECORDING.set(true);
            list.measure(&0, stride).expect("row preceding anchor");
            let frame = list
                .frame::<()>(|_| panic!("rebuilt survivor"))
                .expect("retained frame");
            let projection = frame.rows().map(|row| *row.binding).sum::<usize>();
            RECORDING.set(false);
            (COUNT.get(), projection)
        });
        info_span!("assert", stride).in_scope(|| {
            assert_eq!(projection, (20_000..20_010).sum::<usize>());
            assert_eq!(list.offset(), 1_000_000 + u64::from(stride - 50));
            assert_eq!(requests, 0);
        });
    }
}
