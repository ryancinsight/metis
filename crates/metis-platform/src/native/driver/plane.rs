//! A single retained presentation, bounded by the framebuffer pixel limit.

use super::NativeFrame;
use crate::{Damage, Framebuffer};
use std::io;

pub(super) struct Plane {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
    damage: Damage,
}

impl Plane {
    pub(super) fn new(frame: &Framebuffer) -> io::Result<Self> {
        let mut rgba = Vec::new();
        rgba.try_reserve_exact(frame.rgba8_byte_count())
            .map_err(io::Error::other)?;
        rgba.resize(frame.rgba8_byte_count(), 0);
        frame
            .write_rgba8_tight(&mut rgba)
            .map_err(io::Error::other)?;
        Ok(Self {
            width: frame.width(),
            height: frame.height(),
            rgba,
            damage: Damage::Full,
        })
    }

    pub(super) fn view(&self) -> NativeFrame<'_> {
        NativeFrame {
            width: self.width,
            height: self.height,
            rgba: &self.rgba,
            damage: self.damage,
        }
    }

    pub(super) fn update(&mut self, frame: &Framebuffer, damage: Damage) -> io::Result<()> {
        if (self.width, self.height) == (frame.width(), frame.height()) {
            // The complete plane is exactly height rows of width RGBA pixels.
            let stride = self.rgba.len()
                / usize::try_from(self.height).expect("bounded nonempty framebuffer");
            frame
                .write_rgba8(&mut self.rgba, stride, damage)
                .map_err(io::Error::other)?;
            self.damage = damage;
        } else {
            if damage != Damage::Full {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "a resized native surface requires a full presentation",
                ));
            }
            // Construct before replacing so a failed reservation preserves the old presentation.
            *self = Self::new(frame)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
