//! Windows COM lifetime on the thread owning the native message pump.
//!
//! Enter before starting any background preference or accessibility
//! providers. Both S_OK and S_FALSE acquire one initialization to release.
//! A conflicting apartment is an error, never an instruction to tear down
//! another component's initialization.
#![expect(
    unsafe_code,
    reason = "Thread-bound initialization of the Windows COM apartment"
)]

use std::{ffi::c_void, io, marker::PhantomData, rc::Rc};

#[link(name = "ole32")]
unsafe extern "system" {
    fn CoInitializeEx(reserved: *mut c_void, flags: u32) -> i32;
    fn CoUninitialize();
}

/// The guard cannot cross threads, even before the window is created.
pub(super) struct Apartment(PhantomData<Rc<()>>);

impl Apartment {
    pub(super) fn enter() -> io::Result<Self> {
        const COINIT_APARTMENTTHREADED: u32 = 2;
        // SAFETY: The reserved parameter must be null. The OS either
        // increments this thread's initialization count or reports failure.
        let status = unsafe { CoInitializeEx(std::ptr::null_mut(), COINIT_APARTMENTTHREADED) };
        if status < 0 {
            return Err(io::Error::other(format!(
                "Native window COM initialization failed ({status:#010x})"
            )));
        }
        Ok(Self(PhantomData))
    }
}

impl Drop for Apartment {
    fn drop(&mut self) {
        // SAFETY: Only successful calls construct this non-Send guard.
        // The UI thread drops it after all windows and observers.
        unsafe { CoUninitialize() };
    }
}
