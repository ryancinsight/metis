//! Bounded previews for text and dropped file names.

/// Keep the longest whole-scalar prefix within the payload budget.
/// The three ASCII dots mark truncation outside that budget.
pub(crate) fn truncate_text(value: &str, maximum_bytes: usize) -> String {
    if value.len() <= maximum_bytes {
        return value.to_owned();
    }
    format!("{}...", &value[..value.floor_char_boundary(maximum_bytes)])
}
