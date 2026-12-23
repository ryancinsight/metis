//! Check the actual view used by winit, independently of the automation
//! process's global source. The local probe can only read the current mode.

use objc2_app_kit::NSApplication;
use objc2_foundation::{MainThreadMarker, NSString};
use std::io;

pub(super) fn selected(requested: &str) -> io::Result<bool> {
    let main = MainThreadMarker::new()
        .ok_or_else(|| io::Error::other("AppKit requires the main thread"))?;
    let Some(context) = NSApplication::sharedApplication(main)
        .keyWindow()
        .and_then(|window| window.contentView())
        .and_then(|view| view.inputContext())
    else {
        return Ok(false);
    };
    let target = NSString::from_str(requested);
    if context.selectedKeyboardInputSource().as_deref() == Some(&*target) {
        return Ok(true);
    }
    // Wait for registration and select in this input client, on a fresh
    // hosted desktop only. Confirm the selection on a subsequent pump.
    if requested == "com.apple.inputmethod.Kotoeri.RomajiTyping.Japanese"
        && std::env::var("RUNNER_ENVIRONMENT").as_deref() == Ok("github-hosted")
        && context
            .keyboardInputSources()
            .is_some_and(|sources| sources.containsObject(&target))
    {
        context.setSelectedKeyboardInputSource(Some(&target));
    }
    Ok(false)
}
