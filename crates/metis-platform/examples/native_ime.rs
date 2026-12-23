//! Check OS text composition in a real native field. Only the initial focus
//! uses a local event. No composition or character is supplied by the app.
use metis_platform::{
    Damage, Framebuffer,
    native::{
        AccessibilityTree, CompositionPhase, ModifierState, NativeApplication, NativeFlow,
        NativeSession, WindowConfig, WindowEvent,
        controls::{Change, Control, Controls, Panel},
    },
};
use std::{
    cell::Cell,
    io::{self, Write},
    time::{Duration, Instant},
};

#[cfg(target_os = "macos")]
#[path = "native_ime/appkit.rs"]
mod appkit;

struct Observed<F> {
    panel: Panel<F>,
    preview: bool,
    committed: bool,
    canceled: bool,
}

impl<F: FnMut(&mut Controls, Change) -> io::Result<()>> NativeApplication for Observed<F> {
    type Error = io::Error;

    fn framebuffer(&self) -> &Framebuffer {
        self.panel.framebuffer()
    }
    fn take_damage(&mut self) -> Damage {
        self.panel.take_damage()
    }
    fn accessibility_tree(&self) -> io::Result<Option<AccessibilityTree>> {
        self.panel.accessibility_tree()
    }
    fn take_accessibility_damage(&mut self) -> bool {
        self.panel.take_accessibility_damage()
    }
    fn handle_events(&mut self, events: &[WindowEvent]) -> io::Result<NativeFlow> {
        self.preview = false;
        self.committed = false;
        self.canceled = false;
        for event in events {
            if let WindowEvent::TextComposition { phase, text } = event {
                match phase {
                    CompositionPhase::Updated if !text.is_empty() => self.preview = true,
                    CompositionPhase::Committed => self.committed = true,
                    CompositionPhase::Canceled => self.canceled = true,
                    _ => {}
                }
            }
        }
        self.panel.handle_events(events)
    }
}

fn marker(name: &str) -> io::Result<()> {
    let mut out = io::stdout().lock();
    writeln!(out, "{name}")?;
    out.flush()
}

// The command boundary can report either decoding or argument errors.
fn arguments() -> Result<(char, bool), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    // Use an ASCII code point so normalization of command-line arguments
    // cannot silently change the independent expected UTF-8 representation.
    let scalar = args.next().ok_or("expected hexadecimal Unicode scalar")?;
    let suffix = char::from_u32(u32::from_str_radix(&scalar, 16)?).ok_or("invalid scalar")?;
    let cancel = match args.next().as_deref() {
        None => false,
        Some("--cancel") => true,
        _ => return Err("unknown argument".into()),
    };
    if args.next().is_some() {
        return Err("unexpected argument".into());
    }
    Ok((suffix, cancel))
}

// The command boundary reports both host and application errors.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (suffix, cancel) = arguments()?;
    let changes = Cell::new(0);
    let initial = "Tester";
    let expected = format!("{initial}{suffix}");
    let panel = Panel::new(
        440,
        240,
        "Composition",
        [Control::text_input(1, "Name", initial)],
        |_, change| {
            assert_eq!(change.id, 1);
            changes.set(changes.get() + 1);
            Ok(())
        },
    )?;
    let config = WindowConfig::new("Metis IME verification", 440, 240)?;
    let mut session = NativeSession::open(
        &config,
        Observed {
            panel,
            preview: false,
            committed: false,
            canceled: false,
        },
    )?;
    session.pump(Duration::ZERO)?;
    session.dispatch(&[WindowEvent::KeyDown {
        virtual_key: 9,
        repeated: false,
        modifiers: ModifierState::NONE,
    }])?;
    assert_eq!(session.application().panel.controls().focused(), Some(1));
    let mut baseline = session.application().framebuffer().pixels().to_vec();
    let mut saw_preview = false;
    let mut saw_commit = false;
    let start = Instant::now();
    #[cfg(target_os = "macos")]
    let mut source = std::env::var("METIS_PROBE_INPUT_SOURCE").ok();
    marker("ready")?;
    while start.elapsed() < Duration::from_mins(1) {
        if session.pump(Duration::from_millis(250))? == NativeFlow::Exit {
            break;
        }
        let app = session.application();
        #[cfg(target_os = "macos")]
        if let Some(requested) = &source
            && appkit::selected(requested)?
        {
            marker("source")?;
            source = None;
        }
        let current = app.panel.controls();
        let pixels = app.framebuffer().pixels();
        let committed = if saw_commit || app.committed {
            expected.as_str()
        } else {
            initial
        };
        assert_eq!(
            current.text(1),
            Some(committed),
            "unexpected committed text"
        );
        assert_eq!(
            current.text_selection(1),
            Some(committed.len()..committed.len())
        );
        assert_eq!(changes.get(), usize::from(saw_commit || app.committed));
        if app.committed {
            assert!(
                saw_preview && !saw_commit,
                "commit without independent preview"
            );
            assert!(pixels != baseline, "commit produced no visible change");
            marker("commit")?;
            if !cancel {
                return Ok(());
            }
            saw_commit = true;
            saw_preview = false;
            baseline = pixels.to_vec();
        } else if app.preview && !saw_preview {
            assert!(pixels != baseline, "composition produced no visible change");
            saw_preview = true;
            marker("preview")?;
        } else if app.canceled && saw_commit && saw_preview {
            assert!(
                pixels == baseline,
                "cancel did not restore the committed frame"
            );
            marker("cancel")?;
            return Ok(());
        } else if !saw_preview && pixels != baseline {
            baseline.clear();
            baseline.extend_from_slice(pixels);
        }
    }
    Err("IME journey did not finish".into())
}
