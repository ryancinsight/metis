//! Headless synthetic viewer adapter for the frame tape runner.
use metis_platform::{Color, Framebuffer};
use metis_ui_lang::{SemanticTree, parse_markup};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{Read, stdin};
use std::time::Duration;

type Failure = Box<dyn std::error::Error>;

struct View {
    surface: Framebuffer,
    shift: (i32, i32),
    alpha: u8,
}

impl View {
    fn paint(&mut self) -> Result<(), Failure> {
        let w = i32::try_from(self.surface.width())?;
        let h = i32::try_from(self.surface.height())?;
        let (dx, dy) = self.shift;
        let colors = [
            Color::rgb(94, 201, 98),
            Color::rgb(253, 231, 37),
            Color::rgb(68, 1, 84),
            Color::rgb(59, 82, 139),
        ];
        self.surface.clear(Color::rgba(0, 0, 0, 0));
        for y in 0..h {
            for x in 0..w {
                let u = x * 100 / w;
                let v = y * 80 / h;
                if (0..50).contains(&(u - dx)) && (0..80).contains(&(v - dy)) {
                    let index = usize::from(u - dx >= 25) + 2 * usize::from(v - dy >= 40);
                    self.surface.set_pixel(x, y, colors[index]);
                }
                if (5..15).contains(&u) && (15..25).contains(&v) {
                    self.surface
                        .blend_pixel(x, y, Color::rgba(255, 0, 0, self.alpha));
                }
            }
        }
        let label = format!("Viewport {w}x{h} pan {dx},{dy} overlay {}", self.alpha);
        let doc = parse_markup(&format!("<label id='viewport'>{label}</label>"))?;
        let tree = SemanticTree::from_document(&doc)?;
        let mut digest = DefaultHasher::new();
        self.surface.pixels().hash(&mut digest);
        let probe = usize::try_from((h / 4) * w + w / 10)?;
        let rgba = self.surface.pixels()[probe].rotate_left(8);
        let name = tree.root.name;
        let hash = digest.finish();
        println!(r#"[{w},{h},"{rgba:08x}","{name}","{hash:016x}"]"#);
        Ok(())
    }
}

pub(super) fn drive() -> Result<(), Failure> {
    let mut input = String::new();
    stdin().take(65_537).read_to_string(&mut input)?;
    if input.len() > 65_536 || !(1..=128).contains(&input.lines().count()) {
        return Err("tape capacity".into());
    }
    let mut view: Option<View> = None;
    let mut previous = None;
    super::session_trace(0, &mut Vec::new(), |app, _| {
        for line in input.lines() {
            let mut fields = line.split_ascii_whitespace();
            let ms = fields.next().ok_or("clock")?.parse::<u64>()?;
            let revision = fields.next().ok_or("revision")?;
            if ms > 3_600_000 || previous.is_some_and(|last| ms <= last) || revision.len() != 40 {
                return Err("invalid frame".into());
            }
            previous = Some(ms);
            app.set_now(Duration::from_millis(ms));
            app.advance_transitions();
            let args: Vec<_> = fields.take(6).collect();
            match (view.as_mut(), args.as_slice()) {
                (None, ["mount"]) => {
                    view = Some(View {
                        surface: Framebuffer::new(100, 80)?,
                        shift: (0, 0),
                        alpha: 0,
                    });
                }
                (Some(_), ["stop"]) => {
                    view = None;
                    println!(r#"["stopped"]"#);
                    continue;
                }
                (Some(v), ["drag", x, y, a, b]) => {
                    let pair = |s: &str| s.parse::<u8>().map(i32::from);
                    v.shift.0 += pair(a)? - pair(x)?;
                    v.shift.1 += pair(b)? - pair(y)?;
                }
                (Some(v), ["overlay", alpha]) => v.alpha = alpha.parse()?,
                (Some(v), ["resize", width, height]) => {
                    let (w, h) = (width.parse()?, height.parse()?);
                    if w > 400 || h > 320 {
                        return Err("viewport limit".into());
                    }
                    v.surface = Framebuffer::new(w, h)?;
                }
                (Some(_), ["idle"]) => {}
                _ => return Err("invalid viewer event".into()),
            }
            view.as_mut().ok_or("missing surface")?.paint()?;
        }
        Ok(())
    })?;
    Ok(())
}
