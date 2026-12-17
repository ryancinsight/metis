//! Inspect the actual layout, text and focus pixels after every transition.
use crate::scenario::{Case, Scenario};
use metis_frontend::component::ClinicalForm;
use metis_frontend::reactive::{Store, Subscription, Writable};
use metis_platform::{
    framebuffer::{Color, Framebuffer, Rect},
    rasterizer::{CornerRadius, fill_rect},
    typeface::{TextSize, TextStyle, draw_text},
};
use metis_starter::Greeting;
use metis_ui_lang::{LayoutViewport, compute_layout, parse_markup};
use std::{cell::Cell, fmt::Write, rc::Rc};

pub(super) type Listener = Subscription;
pub(super) struct Host {
    focus: Writable<Option<u8>>,
    active: [Rc<Cell<bool>>; 2],
}

impl Host {
    pub(super) fn new() -> Self {
        Self {
            focus: Writable::new(None),
            active: std::array::from_fn(|_| Rc::default()),
        }
    }

    pub(super) fn focused(&self) -> Option<u8> {
        self.focus.get()
    }

    pub(super) fn listen(&self, key: u8) -> Result<Listener, &'static str> {
        let active = self.active[usize::from(key) - 1].clone();
        let sub = self
            .focus
            .subscribe(move |focused| active.set(*focused == Some(key)));
        sub.is_active()
            .then_some(sub)
            .ok_or("focus listener refused")
    }

    pub(super) fn project(&self, step: usize, rows: &[(u8, String)], focus: Option<u8>) {
        let _span = tracing::info_span!("assert", step, ?focus).entered();
        self.focus.set(focus).expect("focus change");
        assert_eq!(self.focus.subscriber_count(), rows.len());
        let mut markup = String::from("<card style='width:480px;height:80px'>");
        for (key, text) in rows {
            let bg = if self.active[usize::from(*key) - 1].get() {
                "#124389"
            } else {
                "#246823"
            };
            write!(markup,"<label id='row{key}' style='width:480px;height:40px;background:{bg};color:#ffffff'>{text}</label>").expect("write markup");
        }
        markup.push_str("</card>");
        let doc = parse_markup(&markup).expect("real labels");
        let list = compute_layout(&doc, LayoutViewport::new(480, 80)).expect("layout");
        let mut buffer = Framebuffer::new(480, 80).expect("surface");
        list.render_to(&mut buffer);
        let mut reference = Framebuffer::new(480, 80).expect("reference");
        let style = TextStyle::new(Color::WHITE, TextSize::new(14.0).expect("default font"));
        for (i, (key, name)) in rows.iter().enumerate() {
            let id = format!("row{key}");
            let rect = list.element_rect(&id).expect("visible row");
            assert_eq!(rect.y, i32::try_from(i * 40).expect("height"));
            let expected_color = if *key == 1 && step < 2 {
                Color::rgb(18, 67, 137)
            } else {
                Color::rgb(36, 104, 35)
            };
            // The reference draws the expected glyphs at their specified
            // destinations without the markup, layout or display-list paths.
            let top = i32::try_from(i * 40).expect("bounded row");
            fill_rect(
                &mut reference,
                Rect::new(0, top, 480, 40),
                CornerRadius::SQUARE,
                expected_color,
            );
            draw_text(&mut reference, 0, top, name, style);
            let node = doc.find_element_by_id(&id).expect("label");
            assert_eq!(&node.text_content(), name);
        }
        // Compare vacated rows as well, including the completely empty frame.
        let mismatch = buffer
            .pixels()
            .iter()
            .zip(reference.pixels())
            .position(|(a, b)| a != b);
        assert_eq!(mismatch, None, "first divergent pixel at step {step}");
    }
}

fn trace() -> tracing::subscriber::DefaultGuard {
    tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    )
}

fn exercise<C: Case>() {
    let _subscriber = trace();
    let _case = tracing::info_span!("ownership", component = std::any::type_name::<C>()).entered();
    let mut scenario = tracing::info_span!("arrange").in_scope(Scenario::<C>::new);
    for step in 0..=4 {
        tracing::info_span!("act", step).in_scope(|| scenario.advance(step));
    }
}

#[test]
fn clinical_ownership() {
    exercise::<ClinicalForm>();
}
#[test]
fn greeting_ownership() {
    exercise::<Greeting>();
}

#[test]
fn all_short_orders_preserve_identity_and_reject_invalid_edits_atomically() {
    use metis_frontend::component::Keyed;
    let _subscriber = trace();
    let mut rows = tracing::info_span!("arrange").in_scope(|| {
        let mut rows = Keyed::<usize, Greeting>::new();
        for key in 0..3 {
            rows.mount(key, || {
                Ok::<_, std::convert::Infallible>((Greeting::default(), ()))
            })
            .expect("unique key");
            assert!(rows.update(&key, ["Ada", "Lin", "Eve"][key].to_owned()));
        }
        assert!(rows.focus(&1));
        rows
    });
    // All words of length 0..4 over three keys and one nonmember.
    // Enumerate shortest first. Sorting is independent of map membership.
    let mut admitted = 0;
    for length in 0..=4 {
        for mut word in 0..4_usize.pow(length) {
            let order: Vec<_> = (0..length)
                .map(|_| {
                    let digit = word % 4;
                    word /= 4;
                    digit
                })
                .collect();
            let mut sorted = order.clone();
            sorted.sort_unstable();
            let before = rows.order().to_vec();
            let accepted = tracing::info_span!("act", ?order).in_scope(|| rows.reorder(&order));
            tracing::info_span!("assert", ?order).in_scope(|| {
                assert_eq!(accepted, sorted == [0, 1, 2]);
                assert_eq!(rows.order(), if accepted { &order } else { &before });
                assert_eq!(rows.focused(), Some(&1));
                for &key in rows.order() {
                    let name = ["Ada", "Lin", "Eve"][key];
                    assert_eq!(rows.view(&key), Some(Greeting::expected(name).as_str()));
                }
            });
            admitted += usize::from(accepted);
        }
    }
    assert_eq!(admitted, 6);
    assert!(rows.remove(&2));
    assert_eq!(rows.focused(), Some(&1));
    rows.clear_focus();
    assert_eq!(rows.focused(), None);
}

#[test]
fn failed_second_binding_releases_the_first_before_publication() {
    use metis_frontend::component::{Keyed, MountError};
    let _subscriber = trace();
    let mut rows = Keyed::<_, Greeting, (Subscription, Subscription)>::new();
    let (first, second, holders) = tracing::info_span!("arrange").in_scope(|| {
        let first = Writable::new(13);
        let second = Writable::new(17);
        let holders = (0..metis_frontend::reactive::MAX_SUBSCRIBERS)
            .map(|_| second.subscribe(|value| assert_eq!(*value, 17)))
            .collect::<Vec<_>>();
        (first, second, holders)
    });
    let result = tracing::info_span!("act").in_scope(|| {
        rows.mount(7, || {
            let a = first.subscribe(|value| assert_eq!(*value, 13));
            let b = second.subscribe(|value| assert_eq!(*value, 17));
            if !a.is_active() || !b.is_active() {
                return Err("subscriber limit");
            }
            Ok((Greeting::default(), (a, b)))
        })
    });
    tracing::info_span!("assert").in_scope(|| {
        assert_eq!(result, Err(MountError::Binding("subscriber limit")));
        assert_eq!(first.subscriber_count(), 0);
        assert_eq!(second.subscriber_count(), holders.len());
        assert!(rows.order().is_empty());
        assert!(rows.view(&7).is_none());
    });
}
