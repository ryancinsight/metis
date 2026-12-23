//! Independent strings and advances. The software oracle never wraps a paragraph,
//! asks the gallery for a translation or replays its display list.
use super::model::{Command, Gallery, HEBREW};
use super::software::Host;
use metis_frontend::component::Component;
use metis_platform::{
    Color, Framebuffer, Rect, draw_rect_outline,
    rasterizer::CornerRadius,
    typeface::{TextSize, TextStyle, draw_text},
};
use metis_ui_lang::{DisplayCommand, SemanticAction, SemanticRole};
use tracing::info_span;

fn trace() -> tracing::subscriber::DefaultGuard {
    tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    )
}

#[test]
fn catalog_covers_every_state_once_and_only_translates_display_text() {
    let _trace = trace();
    let mut gallery = info_span!("arrange").in_scope(|| Gallery::new(false));
    info_span!("act").in_scope(|| gallery.update(Command::Language));
    info_span!("assert").in_scope(|| {
        let unique: std::collections::HashSet<_> = HEBREW.iter().map(|&(key, _)| key).collect();
        assert_eq!(unique.len(), HEBREW.len());
        assert_eq!(
            unique,
            std::collections::HashSet::from([
                "Export selected items to the workspace archive",
                "Dismiss message",
                "Switch language",
                "High contrast",
                "Standard contrast",
                "Select {item} before exporting",
                "an item"
            ])
        );
        for (key, value) in HEBREW {
            assert!(!value.trim().is_empty());
            assert!(gallery.catalog().resolve(key).is_hit());
        }
        for command in Command::ALL {
            assert!(!gallery.catalog().resolve(command.id()).is_hit());
        }
        assert!(!gallery.view().controls[1].enabled);
    });
    info_span!("act").in_scope(|| gallery.update(Command::Dismiss));
    info_span!("assert").in_scope(|| assert_eq!(gallery.delivery, (1, Some(Command::Language))));
}

struct Expected {
    lang: &'static str,
    high: bool,
    error: bool,
    fallback: bool,
    focus: &'static str,
    count: usize,
    last: &'static str,
}

impl Expected {
    fn labels(&self) -> Vec<(&'static str, &'static str, &'static str)> {
        let mut expected = vec![
            (
                "export",
                "Export selected items to the workspace archive",
                "ייצוא הפריטים שנבחרו לארכיון של סביבת העבודה",
            ),
            ("dismiss", "Dismiss message", "סגירת ההודעה"),
            ("language", "Switch language", "החלפת שפה"),
            if self.high {
                ("contrast", "Standard contrast", "ניגודיות רגילה")
            } else {
                ("contrast", "High contrast", "ניגודיות גבוהה")
            },
        ];
        if self.error {
            expected.push((
                "error",
                "Select an item before exporting",
                "יש לבחור פריט לפני הייצוא",
            ));
        }
        expected
    }

    fn check(&self, host: &Host) {
        let frame = info_span!("act", width = host.width).in_scope(|| host.frame());
        let _span = info_span!(
            "assert",
            lang = self.lang,
            high = self.high,
            error = self.error,
            focus = self.focus
        )
        .entered();
        assert_eq!(host.focus.id(), self.focus);
        let (count, last) = host.gallery.delivery;
        assert_eq!(
            (count, last.map_or("", Command::id)),
            (self.count, self.last)
        );
        let rtl = self.lang == "he";
        let narrow = host.width == 216;
        let expected = self.labels();
        assert_eq!(frame.tree.root.children.len(), expected.len());
        let mut reference =
            Framebuffer::new(frame.image.width(), frame.image.height()).expect("reference");
        reference.clear(if self.high {
            Color::BLACK
        } else {
            Color::WHITE
        });
        let mut top = 12;
        let mut lines = 0;
        for ((id, en, he), node) in expected.into_iter().zip(&frame.tree.root.children) {
            let translated = rtl && !(self.fallback && id == "export");
            let name = if translated { he } else { en };
            let enabled = id != "error" && (id != "dismiss" || self.error);
            assert_eq!(node.id.as_deref(), Some(id));
            assert_eq!(node.name, name);
            assert_eq!(
                node.role,
                if id == "error" {
                    SemanticRole::Status
                } else {
                    SemanticRole::Button
                }
            );
            assert_eq!(node.disabled, id == "dismiss" && !self.error);
            assert_eq!(node.focusable, enabled);
            assert_eq!(node.actions.contains(&SemanticAction::Activate), enabled);
            let bounds = frame.list.element_rect(id).expect("visible");
            let rows = match (narrow, id) {
                (true, "export") => 3,
                (true, "error") => 2,
                _ => 1,
            };
            assert_eq!(bounds, Rect::new(12, top, host.width - 24, 28 + 20 * rows));
            let border = match (self.high, self.focus == id) {
                (true, true) => Color::rgb(255, 255, 0),
                (false, true) => Color::rgb(0, 84, 180),
                (true, false) => Color::WHITE,
                (false, false) => Color::rgb(148, 166, 187),
            };
            draw_rect_outline(&mut reference, bounds, 2, CornerRadius::SQUARE, border);
            let ink = match (self.high, id, enabled) {
                (true, "error", _) => Color::rgb(255, 188, 128),
                (true, _, false) => Color::rgb(192, 192, 192),
                (true, _, true) => Color::WHITE,
                (false, "error", _) => Color::rgb(158, 31, 45),
                (false, _, false) => Color::rgb(88, 99, 115),
                (false, _, true) => Color::rgb(24, 45, 66),
            };
            paint_label(&mut reference, bounds, name, translated, ink, rows);
            lines += rows;
            top += bounds.height + 8;
        }
        assert_eq!(
            frame
                .list
                .commands()
                .iter()
                .filter(|c| matches!(c, DisplayCommand::DrawText { .. }))
                .count(),
            usize::try_from(lines).expect("line count")
        );
        let mismatch = frame
            .image
            .pixels()
            .iter()
            .zip(reference.pixels())
            .position(|(a, b)| a != b);
        assert_eq!(
            mismatch, None,
            "first divergent pixel in the complete frame"
        );
    }
}

// Pin visual order independently of the host. Hebrew runs below are written
// leftmost glyph first. Widths are ceilings of independent hmtx sums at
// 16 px/em (1,000 units/em). The unwrapped English origin is always 14.
fn paint_label(
    reference: &mut Framebuffer,
    bounds: Rect,
    name: &str,
    rtl: bool,
    ink: Color,
    rows: i32,
) {
    let runs: &[(&str, i32)] = match (rows, rtl, name) {
        (3, true, _) => &[
            ("ורחבנש םיטירפה אוציי", 150),
            ("תביבס לש ןויכראל", 121),
            ("הדובעה", 52),
        ],
        (3, false, _) => &[
            ("Export selected items", 153),
            ("to the workspace", 120),
            ("archive", 51),
        ],
        (2, true, _) => &[("ינפל טירפ רוחבל שי", 130), ("אוצייה", 45)],
        (2, false, _) => &[("Select an item before", 152), ("exporting", 67)],
        (1, true, "ייצוא הפריטים שנבחרו לארכיון של סביבת העבודה") => {
            &[("הדובעה תביבס לש ןויכראל ורחבנש םיטירפה אוציי", 331)]
        }
        (1, true, "סגירת ההודעה") => &[("העדוהה תריגס", 100)],
        (1, true, "החלפת שפה") => &[("הפש תפלחה", 80)],
        (1, true, "ניגודיות גבוהה") => &[("ההובג תוידוגינ", 104)],
        (1, true, "ניגודיות רגילה") => &[("הליגר תוידוגינ", 101)],
        (1, true, "יש לבחור פריט לפני הייצוא") => {
            &[("אוצייה ינפל טירפ רוחבל שי", 180)]
        }
        (1, false, _) => &[(name, 0)],
        _ => panic!("unexpected layout for {name}"),
    };
    let style = TextStyle::new(ink, TextSize::new(16.).expect("em"));
    let mut y = bounds.y + 14;
    for &(visual, advance) in runs {
        let x = if rtl {
            bounds.x + bounds.width - 14 - advance
        } else {
            bounds.x + 14
        };
        draw_text(reference, x, y, visual, style);
        y += 20;
    }
}

fn click_center(host: &mut Host, id: &str) {
    let rect = host.frame().list.element_rect(id).expect("visible button");
    host.click(rect.x + rect.width / 2, rect.y + rect.height / 2);
}

#[test]
fn switches_preserve_commands_focus_and_unclipped_names() {
    let _trace = trace();
    for width in [216, 480] {
        let mut host = info_span!("arrange", width).in_scope(|| Host::new(width, false));
        let mut e = Expected {
            lang: "en",
            high: false,
            error: false,
            fallback: false,
            focus: "export",
            count: 0,
            last: "",
        };
        e.check(&host);
        click_center(&mut host, "dismiss");
        e.check(&host);
        host.tab();
        e.focus = "language";
        e.check(&host);
        host.enter();
        e.lang = "he";
        e.count += 1;
        e.last = "language";
        e.check(&host);
        host.tab();
        host.enter();
        e.high = true;
        e.focus = "contrast";
        e.count += 1;
        e.last = "contrast";
        e.check(&host);
        host.tab();
        host.enter();
        e.error = true;
        e.focus = "export";
        e.count += 1;
        e.last = "export";
        e.check(&host);
        host.tab();
        host.enter();
        e.error = false;
        e.count += 1;
        e.last = "dismiss";
        e.check(&host);
        host.enter();
        e.error = true;
        e.count += 1;
        e.last = "export";
        e.check(&host);
        click_center(&mut host, "language");
        e.lang = "en";
        e.focus = "language";
        e.count += 1;
        e.last = "language";
        e.check(&host);
        host.tab();
        host.enter();
        e.high = false;
        e.focus = "contrast";
        e.count += 1;
        e.last = "contrast";
        e.check(&host);
        click_center(&mut host, "dismiss");
        e.error = false;
        e.focus = "export";
        e.count += 1;
        e.last = "dismiss";
        e.check(&host);
        host.enter();
        e.error = true;
        e.count += 1;
        e.last = "export";
        e.check(&host);
    }
}

#[test]
fn missing_action_keeps_source_direction_and_dispatches_in_hebrew() {
    let _trace = trace();
    let mut host = info_span!("arrange").in_scope(|| Host::new(216, true));
    info_span!("act").in_scope(|| {
        host.tab();
        host.enter();
        click_center(&mut host, "export");
    });
    info_span!("assert").in_scope(|| {
        assert_eq!(
            host.gallery.view().missing,
            Some("Export selected items to the workspace archive")
        );
        Expected {
            lang: "he",
            high: false,
            error: true,
            fallback: true,
            focus: "export",
            count: 2,
            last: "export",
        }
        .check(&host);
    });
}

// Each positive integer width is its own case, in ascending order. A line
// fits iff its integer capacity in font units reaches the hmtx sum. In
// particular 332.016 px cannot be rounded down to 332.
#[test]
fn first_single_line_width_matches_the_embedded_advances() {
    let _trace = trace();
    let mut host = info_span!("arrange").in_scope(|| Host::new(216, false));
    host.enter();
    for (lang, action_units, error_units) in [("en", 20751, 13924), ("he", 20661, 11190)] {
        for width in 216..=480 {
            host.width = width;
            let frame = info_span!("act", lang, width).in_scope(|| host.frame());
            info_span!("assert", lang, width).in_scope(|| {
                for (id, units) in [("export", action_units), ("error", error_units)] {
                    let bounds = frame.list.element_rect(id).expect("laid out");
                    assert_eq!(
                        bounds.height == 48,
                        (width - 52) * 1000 >= units * 16,
                        "{lang} {id} at {width}"
                    );
                    assert!(bounds.y + bounds.height <= 400);
                }
            });
        }
        click_center(&mut host, "language");
    }
}
