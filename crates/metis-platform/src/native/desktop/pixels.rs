//! Retained opaque RGB image. Swap buffers have independent histories.
use super::config::validate_size;
use crate::{Clip, Framebuffer, Rect};
use std::{io, num::NonZeroU32, rc::Rc};
use winit::window::Window;

#[derive(Default)]
pub(super) struct Pixels {
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) rgb: Vec<u32>,
}

impl Pixels {
    pub(super) fn update(&mut self, frame: &Framebuffer, region: Option<Rect>) -> io::Result<()> {
        let (width, height) = (frame.width(), frame.height());
        validate_size(width, height)?;
        let changed = (width, height) != (self.width, self.height);
        if changed {
            let len = frame.pixels().len();
            self.rgb
                .try_reserve_exact(len.saturating_sub(self.rgb.len()))
                .map_err(io::Error::other)?;
            self.rgb.resize(len, 0);
            (self.width, self.height) = (width, height);
        }
        // Clip to the source before forming row offsets. Each end is <= width*height.
        let stride = width as usize;
        if let Some(rect) = region.filter(|_| !changed) {
            let clip = Clip::from_rect(rect, width, height);
            for y in clip.top()..clip.bottom() {
                let row = y as usize * stride;
                let range = row + clip.left() as usize..row + clip.right() as usize;
                copy_rgb(&mut self.rgb[range.clone()], &frame.pixels()[range]);
            }
        } else {
            copy_rgb(&mut self.rgb, frame.pixels());
        }
        Ok(())
    }
}

fn copy_rgb(dest: &mut [u32], source: &[u32]) {
    for (out, argb) in dest.iter_mut().zip(source) {
        *out = argb & 0x00ff_ffff;
    }
}

pub(super) struct Display {
    surface: softbuffer::Surface<Rc<Window>, Rc<Window>>,
    pub(super) window: Rc<Window>,
    pub(super) pixels: Pixels,
    surface_size: (u32, u32),
}

impl Display {
    pub(super) fn new(window: Window) -> io::Result<Self> {
        let window = Rc::new(window);
        let context =
            softbuffer::Context::new(window.clone()).map_err(|error| display_error(&error))?;
        let surface = softbuffer::Surface::new(&context, window.clone())
            .map_err(|error| display_error(&error))?;
        Ok(Self {
            surface,
            window,
            pixels: Pixels::default(),
            surface_size: (0, 0),
        })
    }

    pub(super) fn draw(&mut self) -> io::Result<()> {
        let (Some(width), Some(height)) = (
            NonZeroU32::new(self.pixels.width),
            NonZeroU32::new(self.pixels.height),
        ) else {
            // An OS exposure can precede the application's first presentation.
            return Ok(());
        };
        let size = self.window.inner_size();
        if size.width == 0 || size.height == 0 {
            return Ok(());
        }
        let next_size = (self.pixels.width, self.pixels.height);
        if next_size != self.surface_size {
            self.surface
                .resize(width, height)
                .map_err(|error| display_error(&error))?;
            self.surface_size = next_size;
        }
        let mut buffer = self
            .surface
            .buffer_mut()
            .map_err(|error| display_error(&error))?;
        buffer.copy_from_slice(&self.pixels.rgb);
        self.window.pre_present_notify();
        buffer.present().map_err(|error| display_error(&error))
    }
}

fn display_error(error: &softbuffer::SoftBufferError) -> io::Error {
    io::Error::other(format!("desktop framebuffer: {error}"))
}
