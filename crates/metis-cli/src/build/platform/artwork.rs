//! Select one package-relative filename for both the file and its launcher.
use super::{Application, BTreeSet, Path, Platform};
use crate::branding;

pub(super) struct Artwork {
    pub(super) name: String,
    pub(super) built_in: Option<&'static [u8]>,
}

impl Platform {
    pub(super) fn artwork(self, application: &Application) -> Artwork {
        let (stem, extension, bytes) = match self {
            Self::Linux => ("metis-mark", "png", branding::LINUX),
            Self::MacOs => ("application", "icns", branding::MACOS),
        };
        let mut occupied = BTreeSet::new();
        for resource in &application.resources {
            let name = &resource.destination;
            let path = Path::new(name);
            let supplied = match self {
                // Retain the first declared SVG/PNG as the Linux launcher icon.
                Self::Linux => path.extension().is_some_and(|ext| {
                    ext.eq_ignore_ascii_case("svg") || ext.eq_ignore_ascii_case("png")
                }),
                Self::MacOs => name.eq_ignore_ascii_case("application.icns"),
            };
            if supplied {
                return Artwork {
                    name: name.clone(),
                    built_in: None,
                };
            }
            occupied.insert(name.split('/').next().unwrap_or(name).to_lowercase());
        }
        // Each resource occupies at most one top-level name. Even when a
        // directory has the default filename, N+1 candidates suffice for N names.
        let mut name = format!("{stem}.{extension}");
        for suffix in 1..=occupied.len() {
            if !occupied.contains(&name) {
                break;
            }
            name = format!("{stem}-{suffix}.{extension}");
        }
        Artwork {
            name,
            built_in: Some(bytes),
        }
    }
}
