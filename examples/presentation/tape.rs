//! Headless synthetic viewer adapter for the frame tape runner.
use iris::{color::map::Viridis, plot::PlotViewport};
use metis_platform::{Color, Framebuffer};
use metis_ui_lang::{SemanticTree, parse_markup};
use std::io::{Read, stdin};
use std::time::Duration;

#[path = "../../crates/metis-web/examples/canvas_input/field.rs"]
mod field;

type Failure = Box<dyn std::error::Error>;

struct View {
    surface: Framebuffer,
    viewport: PlotViewport,
    source: iris::plot::Heatmap<'static>,
    pixels: Vec<u8>,
    columns: [Option<usize>; 100],
    alpha: u8,
    since: u64,
}

impl View {
    fn paint(&mut self, ms: u64) -> Result<(), Failure> {
        let alpha = u8::try_from(u64::from(self.alpha) * (ms - self.since).min(16) / 16)?;
        let width = i32::try_from(self.surface.width())?;
        let height = i32::try_from(self.surface.height())?;
        self.source
            .render_rgba8(
                Viridis,
                self.viewport,
                [100, 80],
                &mut self.pixels,
                &mut self.columns,
            )
            .ok_or("Iris render")?;
        for y in 0..height {
            for x in 0..width {
                let column = x * 100 / width;
                let row = y * 80 / height;
                let index = usize::try_from((row * 100 + column) * 4)?;
                let [red, green, blue, opacity] = self.pixels[index..index + 4].try_into()?;
                self.surface
                    .set_pixel(x, y, Color::rgba(red, green, blue, opacity));
                if (5..15).contains(&column) && (15..25).contains(&row) {
                    self.surface
                        .blend_pixel(x, y, Color::rgba(255, 0, 0, alpha));
                }
            }
        }
        let label = format!("Viewport {width}x{height} overlay {alpha}");
        let doc = parse_markup(&format!("<label id='viewport'>{label}</label>"))?;
        let tree = SemanticTree::from_document(&doc)?;

        let probe = usize::try_from((height / 4) * width + width / 10)?;
        let rgba = self.surface.pixels()[probe].rotate_left(8);
        let name = tree.root.name;
        let mut hash = 0xcbf2_9ce4_8422_2325_u64;
        for pixel in self.surface.pixels() {
            for byte in pixel.rotate_left(8).to_be_bytes() {
                hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
            }
        }
        println!(r#"[{width},{height},"{rgba:08x}","{name}","{hash:016x}"]"#);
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
            let _ = app.advance_transitions();
            let args: Vec<_> = fields.take(6).collect();
            match (view.as_mut(), args.as_slice()) {
                (None, ["mount"]) => {
                    view = Some(View {
                        surface: Framebuffer::new(100, 80)?,
                        viewport: PlotViewport::identity(),
                        source: field::fixture()?,
                        pixels: vec![0; 32_000],
                        columns: [None; 100],
                        alpha: 0,
                        since: ms,
                    });
                }
                (Some(_), ["stop"]) => {
                    view = None;
                    println!(r#"["stopped"]"#);
                    continue;
                }
                (Some(view), ["drag", x, y, a, b]) => {
                    let pair = |s: &str| s.parse::<u8>().map(f64::from);
                    let dx = (pair(a)? - pair(x)?) / 100.0;
                    let dy = (pair(y)? - pair(b)?) / 80.0;
                    view.viewport = view.viewport.panned([dx, dy]).ok_or("pan")?;
                }
                (Some(view), ["overlay", alpha]) => {
                    view.alpha = alpha.parse()?;
                    view.since = ms;
                }
                (Some(view), ["resize", width, height]) => {
                    let (w, h) = (width.parse()?, height.parse()?);
                    if w > 400 || h > 320 {
                        return Err("viewport limit".into());
                    }
                    view.surface = Framebuffer::new(w, h)?;
                }
                (Some(_), ["idle"]) => {}
                _ => return Err("invalid viewer event".into()),
            }
            view.as_mut().ok_or("missing surface")?.paint(ms)?;
        }
        Ok(())
    })?;
    Ok(())
}
