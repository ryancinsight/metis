//! `PyO3` access to the bounded Rust software presentation contract.

use crate::error::map_error;
use metis_platform::framebuffer::{Color, Framebuffer, Rect as RustRect};
use metis_platform::{DeviceRect, TexelRect};
use metis_ui_lang::{ImagePlacement, ImageSampling, RasterImage};
use pyo3::prelude::*;
use pyo3::types::PyBytes;

/// Integer rectangle used for image crops and canvas destinations.
#[pyclass(frozen, name = "Rect")]
pub(crate) struct PyRect {
    inner: RustRect,
}

#[pymethods]
impl PyRect {
    /// Creates a half-open rectangle.
    #[new]
    fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self {
            inner: RustRect::new(x, y, width, height),
        }
    }

    /// Returns the left coordinate.
    #[getter]
    fn x(&self) -> i32 {
        self.inner.x
    }

    /// Returns the top coordinate.
    #[getter]
    fn y(&self) -> i32 {
        self.inner.y
    }

    /// Returns the horizontal extent.
    #[getter]
    fn width(&self) -> i32 {
        self.inner.width
    }

    /// Returns the vertical extent.
    #[getter]
    fn height(&self) -> i32 {
        self.inner.height
    }
}

/// Immutable row-major RGBA image owned by Rust.
#[pyclass(frozen, name = "RasterImage")]
pub(crate) struct PyRasterImage {
    inner: RasterImage,
}

#[pymethods]
impl PyRasterImage {
    /// Creates an image from exact row-major RGBA bytes.
    #[new]
    fn new(width: u32, height: u32, rgba: Vec<u8>) -> PyResult<Self> {
        RasterImage::from_rgba_bytes(width, height, rgba)
            .map(|inner| Self { inner })
            .map_err(|error| map_error(&error))
    }

    /// Returns the horizontal pixel count.
    #[getter]
    fn width(&self) -> u32 {
        self.inner.width()
    }

    /// Returns the vertical pixel count.
    #[getter]
    fn height(&self) -> u32 {
        self.inner.height()
    }
}

/// Bounded Rust software canvas for Python composition.
#[pyclass(name = "Canvas")]
pub(crate) struct Canvas {
    framebuffer: Framebuffer,
}

#[pymethods]
impl Canvas {
    /// Allocates a transparent canvas under the shared framebuffer limit.
    #[new]
    fn new(width: u32, height: u32) -> PyResult<Self> {
        Framebuffer::new(width, height)
            .map(|framebuffer| Self { framebuffer })
            .map_err(|error| map_error(&error))
    }

    /// Returns the horizontal pixel count.
    #[getter]
    fn width(&self) -> u32 {
        self.framebuffer.width()
    }

    /// Returns the vertical pixel count.
    #[getter]
    fn height(&self) -> u32 {
        self.framebuffer.height()
    }

    /// Replaces every pixel with a straight RGBA color.
    fn clear(&mut self, red: u8, green: u8, blue: u8, alpha: u8) {
        self.framebuffer.clear(Color::rgba(red, green, blue, alpha));
    }

    /// Composites a validated image crop into the canvas with nearest sampling.
    ///
    /// # Errors
    /// Returns a `ValueError` carrying the stable Metis error code when the
    /// source crop or destination rectangle is invalid.
    fn draw_image(
        &mut self,
        image: &PyRasterImage,
        source: &PyRect,
        destination: &PyRect,
    ) -> PyResult<()> {
        let placement = ImagePlacement::new(
            image.inner.clone(),
            TexelRect::new(source.inner),
            DeviceRect::new(destination.inner),
            ImageSampling::Nearest,
        )
        .map_err(|error| map_error(&error))?;
        placement.render_to(&mut self.framebuffer);
        Ok(())
    }

    /// Returns a cold-boundary copy of row-major straight RGBA bytes.
    ///
    /// # Errors
    /// Returns a `MemoryError` if Python cannot allocate the result bytes.
    fn to_rgba<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyBytes>> {
        let framebuffer = &self.framebuffer;
        PyBytes::new_with(py, framebuffer.rgba8_byte_count(), |bytes| {
            py.detach(|| framebuffer.write_rgba8_tight(bytes))
                .map_err(|error| map_error(&error))
        })
    }
}
