//! Native Android command entry for a Metis activity. No WebView or allocator required.
//! Java owns permission requests, Android objects and lifecycle notifications.
//! Rust sees only a bounded primitive command and an activity state snapshot.
#![no_std]
#![forbid(unsafe_code)]

/// Result when the Activity is paused or its required permission is unavailable.
pub const INACTIVE: i32 = -1;
/// Result for a command or protocol version that the plugin does not recognize.
pub const UNSUPPORTED: i32 = -2;
/// Version of the scalar message ABI used by MetisBridge.java.
pub const VERSION: i32 = 1;

/// Native command. The plugin owns its positive operation codes and payload schema.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Command {
    /// Positive application-defined operation.
    pub operation: i32,
    /// Four scalar fields. Camera buffers and platform handles stay in the Activity.
    pub args: [i32; 4],
}

/// Invoke a plugin synchronously only for the current version and a resumed, authorized Activity.
/// This guard supplements the Android permissions enforced by the OS.
#[must_use]
pub fn invoke(version: i32, state: i32, cmd: Command, plugin: impl FnOnce(Command) -> i32) -> i32 {
    if version != VERSION || cmd.operation <= 0 {
        return UNSUPPORTED;
    }
    // Bit 0 is resumed, bit 1 is the required OS permission. Reject unknown bits.
    if state != 3 {
        return INACTIVE;
    }
    plugin(cmd)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle_and_version_are_checked_before_dispatch() {
        let cmd = Command {
            operation: 1,
            args: [0; 4],
        };
        for state in [0, 1, 2, 4, 7] {
            assert_eq!(invoke(VERSION, state, cmd, |_| 77), INACTIVE);
        }
        assert_eq!(invoke(2, 3, cmd, |_| 77), UNSUPPORTED);
        assert_eq!(invoke(VERSION, 3, cmd, |_| 77), 77);
    }
}
