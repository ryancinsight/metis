//! The layout engine measures each text child as one line. Break in logical
//! order with its own font metrics, then place at the inline start edge. For a
//! single run of unpointed Hebrew letters and interword spaces, each scalar
//! is one grapheme with the same resolved odd level. Reversing *each line*
//! gives visual order. Reject other input before applying this restricted rule.
use super::model::{Command, EM, GAP, Gallery, Row, SPACE, STROKE, Theme};
use metis_frontend::component::Component;
use metis_platform::{
    Framebuffer,
    typeface::{TextSize, TextStyle},
};
use metis_ui_lang::{
    AlignItems, Color, DisplayList, DomDocument, DomElement, DomNode, EdgeValues, LayoutViewport,
    SemanticAction, SemanticTree, compute_layout,
};

fn color(hex: &str) -> Color {
    Color::from_hex(hex).expect("gallery color")
}

fn element(row: &Row, theme: Theme, focus: Command, available: i32) -> DomNode {
    let status = row.id == "error";
    let mut el = DomElement::new(if status { "status" } else { "button" });
    for (key, value) in [
        ("id", row.id),
        ("aria-label", &row.name),
        ("lang", row.lang.tag()),
        ("dir", row.direction()),
    ] {
        el.attributes.insert(key.into(), value.into());
    }
    if !status && !row.enabled {
        el.attributes.insert("disabled".into(), "true".into());
    }
    let style = &mut el.computed_style;
    style.padding = EdgeValues::all(SPACE);
    style.border_width = EdgeValues::all(STROKE);
    style.border_color = color(if row.id == focus.id() {
        theme.focus
    } else {
        theme.border
    });
    style.background_color = Some(color(theme.paper));
    style.text_color = color(row.ink);
    style.font_size = EM;
    let rtl = row.direction() == "rtl";
    if rtl {
        style.align_items = AlignItems::FlexEnd;
        assert!(row.name.chars().all(|ch| matches!(ch, 'א'..='ת' | ' ')));
    } else {
        assert!(row.name.is_ascii());
    }
    let text = TextStyle::new(style.text_color, TextSize::new(f64::from(EM)).expect("em"));
    let fits = |line: &str| text.advance(line) <= f64::from(available);
    let visual = |line: &str| {
        DomNode::Text(if rtl {
            line.chars().rev().collect()
        } else {
            line.to_owned()
        })
    };
    // The catalog uses single spaces. Positive advances make the longest
    // fitting word prefix unique. A word wider than the panel is a failure.
    let mut rest = row.name.as_str();
    while !fits(rest) {
        let split = rest
            .rmatch_indices(' ')
            .find(|(i, _)| fits(&rest[..*i]))
            .expect("word fits")
            .0;
        el.children.push(visual(&rest[..split]));
        rest = &rest[split + 1..];
    }
    el.children.push(visual(rest));
    DomNode::Element(Box::new(el))
}

pub(super) struct Frame {
    pub tree: SemanticTree,
    pub list: DisplayList,
    pub image: Framebuffer,
}

pub(super) struct Host {
    pub gallery: Gallery,
    pub focus: Command,
    pub width: i32,
}

impl Host {
    pub fn new(width: i32, incomplete: bool) -> Self {
        Self {
            gallery: Gallery::new(incomplete),
            focus: Command::Export,
            width,
        }
    }

    pub fn frame(&self) -> Frame {
        let panel = self.gallery.view();
        let mut root = DomElement::new("main");
        root.computed_style.padding = EdgeValues::all(SPACE);
        root.computed_style.gap = GAP;
        let available = self.width - 2 * (SPACE + STROKE + SPACE);
        root.children = panel
            .controls
            .iter()
            .chain(&panel.error)
            .map(|row| element(row, panel.theme, self.focus, available))
            .collect();
        let doc = DomDocument::new(root);
        let tree = SemanticTree::from_document(&doc).expect("accessible controls");
        let viewport = LayoutViewport::new(self.width, 400);
        let list = compute_layout(&doc, viewport).expect("layout");
        let mut pixels =
            Framebuffer::new(self.width.try_into().expect("width"), 400).expect("frame");
        pixels.clear(color(panel.theme.paper));
        list.render_to(&mut pixels);
        Frame {
            tree,
            list,
            image: pixels,
        }
    }

    pub fn tab(&mut self) {
        let frame = self.frame();
        let order: Vec<_> = frame
            .tree
            .root
            .children
            .iter()
            .filter(|node| node.focusable)
            .map(|node| {
                Command::ALL
                    .into_iter()
                    .find(|c| Some(c.id()) == node.id.as_deref())
                    .expect("bound command")
            })
            .collect();
        let i = order
            .iter()
            .position(|c| *c == self.focus)
            .expect("live focus");
        self.focus = order[(i + 1) % order.len()];
    }

    pub fn click(&mut self, x: i32, y: i32) {
        let frame = self.frame();
        if let Some(command) = Command::ALL.into_iter().find(|c| {
            frame
                .list
                .element_rect(c.id())
                .is_some_and(|r| r.contains(x, y))
        }) {
            self.activate(&frame, command);
        }
    }

    pub fn enter(&mut self) {
        self.activate(&self.frame(), self.focus);
    }

    fn activate(&mut self, frame: &Frame, command: Command) {
        let _span = tracing::info_span!("act", ?command).entered();
        if frame.tree.root.children.iter().any(|n| {
            n.id.as_deref() == Some(command.id()) && n.actions.contains(&SemanticAction::Activate)
        }) {
            self.gallery.update(command);
            self.focus = command.focus_after();
        }
    }
}
