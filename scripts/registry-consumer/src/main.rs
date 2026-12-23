//! External application exercising the public software and desktop package boundaries.
#![forbid(unsafe_code)]
mod text;
mod viewport;

#[cfg(all(feature = "desktop", any(target_os = "macos", target_os = "linux")))]
fn desktop_config() {
    use metis_platform::native::{MAX_FRAME_DIMENSION, MAX_TITLE_UNITS, WindowConfig};
    use std::io::ErrorKind;
    let title = "Métis 東京";
    let config = WindowConfig::new(title, 641, 479).expect("valid client size");
    assert_eq!(config.title(), title);
    assert_eq!((config.width(), config.height()), (641, 479));
    // A supplementary scalar consumes two UTF-16 title units.
    let full = "🪟".repeat(MAX_TITLE_UNITS / 2);
    assert!(WindowConfig::new(&full, MAX_FRAME_DIMENSION, 1).is_ok());
    for (name, w, h) in [
        (format!("{full}a"), 641, 479),
        (title.to_owned(), MAX_FRAME_DIMENSION + 1, 1),
        (title.to_owned(), MAX_FRAME_DIMENSION, MAX_FRAME_DIMENSION),
        (title.to_owned(), 0, 1),
    ] {
        assert_eq!(
            WindowConfig::new(name, w, h)
                .expect_err("reject config")
                .kind(),
            ErrorKind::InvalidInput
        );
    }
    println!("Verified desktop client dimensions, area and UTF-16 title limits.");
}

fn main() {
    #[cfg(all(feature = "desktop", any(target_os = "macos", target_os = "linux")))]
    desktop_config();
    viewport::check();
    text::check();
}
