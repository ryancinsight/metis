//! Exercise the shell artwork on the same HWND creation path as the native
//! renderer and the `WebView2` parent. The test executable carries the CLI icon.
#![cfg(windows)]
#![expect(
    unsafe_code,
    reason = "read-only Win32 queries against the test thread's own live window"
)]

use metis_platform::native::{NativeSurface, WindowConfig, WindowVisibility};
use std::ffi::c_void;
type Window = *mut c_void;
const WM_GETICON: u32 = 0x007f;

#[link(name = "user32")]
unsafe extern "system" {
    fn FindWindowW(class: *const u16, title: *const u16) -> Window;
    fn SendMessageW(hwnd: Window, message: u32, kind: usize, data: isize) -> isize;
    fn GetWindowThreadProcessId(hwnd: Window, process: *mut u32) -> u32;
}

#[test]
fn caption_and_switcher_have_separate_icons_before_show_and_after_reopen() {
    let _trace = tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    );
    let _test = tracing::info_span!("window_identity").entered();
    let (config, title) = tracing::info_span!("arrange").in_scope(|| {
        let name = format!("Metis icon test {}", std::process::id());
        let config = WindowConfig::with_visibility(&name, 128, 96, WindowVisibility::Hidden)
            .expect("hidden configuration");
        (config, name.encode_utf16().chain([0]).collect::<Vec<_>>())
    });
    let mut surface =
        tracing::info_span!("act").in_scope(|| NativeSurface::new(&config).expect("create"));
    for reopen in [false, true] {
        let (small, large) = tracing::info_span!("act", reopen).in_scope(|| {
            if reopen {
                surface.close().expect("close");
                surface.reopen().expect("reopen");
            }
            // SAFETY: title is terminated and lives through this call. Only
            // query handles that the OS associates with the current process.
            let hwnd = unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) };
            assert!(!hwnd.is_null());
            let mut process = 0;
            // SAFETY: The output points to a live DWORD.
            unsafe { GetWindowThreadProcessId(hwnd, &raw mut process) };
            assert_eq!(process, std::process::id());
            // SAFETY: synchronous, scalar-only queries on the live test HWND.
            unsafe {
                (
                    SendMessageW(hwnd, WM_GETICON, 0, 0),
                    SendMessageW(hwnd, WM_GETICON, 1, 0),
                )
            }
        });
        let _assert = tracing::info_span!("assert", reopen).entered();
        assert_ne!(small, 0, "caption icon");
        assert_ne!(large, 0, "switcher icon");
        assert_ne!(small, large);
    }
}
