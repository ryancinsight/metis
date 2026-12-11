//! End-to-end scientific packet-to-canvas qualification fixture.

#[cfg(any(test, target_arch = "wasm32"))]
mod scientific {
    use iris::{
        color::NamedColorMap,
        plot::{ColorScale, Heatmap, HeatmapSample, PlotKind, PlotRange, PlotViewport},
    };
    use iris_plot_wire::HeatmapPacket;
    use std::io;

    pub(super) const SIZE: [u32; 2] = [6, 4];
    pub(super) const PACKET_BYTES: usize = 104;
    const SCALE: ColorScale<'_> = ColorScale {
        label: "Pressure (Pa)",
        map: NamedColorMap::Viridis,
    };

    pub(super) fn render(bytes: &[u8]) -> io::Result<([u8; 96], HeatmapSample)> {
        if bytes.len() != PACKET_BYTES {
            return Err(io::Error::other("fixture packet length differs"));
        }
        let packet = HeatmapPacket::new(bytes, Default::default()).map_err(io::Error::other)?;
        if packet.shape() != [2, 3] || packet.scalar_count() != 11 {
            return Err(io::Error::other("fixture shape differs"));
        }
        let mut storage = [0.0; 11];
        let view = packet
            .decode_into(&mut storage, "Pressure slice", ["X (m)", "Y (m)"], SCALE)
            .map_err(io::Error::other)?;
        let PlotKind::Heatmap {
            x, y, field, scale, ..
        } = view.kind()
        else {
            return Err(io::Error::other("decoded plot is not a heatmap"));
        };
        let range = PlotRange::from_values(field.as_slice().iter().copied())
            .ok_or_else(|| io::Error::other("missing finite colors"))?;
        let heatmap =
            Heatmap::new(x, y, field, range).ok_or_else(|| io::Error::other("invalid heatmap"))?;
        let viewport = PlotViewport::identity();
        let mut pixels = [0; 96];
        heatmap
            .render_rgba8(scale.map, viewport, SIZE, &mut pixels, &mut [None; 6])
            .ok_or_else(|| io::Error::other("invalid framebuffer"))?;
        let sample = heatmap
            .sample(viewport, [0.25, 0.75])
            .ok_or_else(|| io::Error::other("missing source cell"))?;
        Ok((pixels, sample))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const PACKET: [u8; PACKET_BYTES] = [
            0x49, 0x52, 0x49, 0x53, 0x2d, 0x48, 0x4d, 0x01, 0x03, 0x00, 0x00, 0x00, 0x02, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf0, 0x3f, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x08, 0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x22, 0x40, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0xf0, 0x3f, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x08, 0x40,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0xd0, 0x3f, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xe0, 0x3f, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0xe8, 0x3f, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf0, 0x3f, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0xf8, 0x7f,
        ];

        #[test]
        fn independently_encoded_packet_renders_expected_pixels_and_source_cell() {
            let (pixels, sample) = render(&PACKET).expect("render");
            let upper = [
                94, 201, 98, 255, 253, 231, 37, 255, 253, 231, 37, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                0, 0, 0,
            ];
            let lower = [
                68, 1, 84, 255, 59, 82, 139, 255, 59, 82, 139, 255, 33, 145, 140, 255, 33, 145,
                140, 255, 33, 145, 140, 255,
            ];
            for (row, expected) in pixels.chunks_exact(24).zip([upper, upper, lower, lower]) {
                assert_eq!(row, expected);
            }
            assert_eq!([sample.row, sample.column], [1, 1]);
            assert_eq!(sample.value.map(f64::to_bits), Some(1.0_f64.to_bits()));
            assert!(render(&PACKET[..103]).is_err());
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use super::scientific::{self, PACKET_BYTES, SIZE};
    use metis_web::{CanvasFrame, CanvasSurface};
    use moirai_pal::wasm::WebDocument;
    use std::io;

    struct Frame([u8; 96]);

    impl CanvasFrame for Frame {
        fn width(&self) -> u32 {
            SIZE[0]
        }

        fn height(&self) -> u32 {
            SIZE[1]
        }

        fn rgba(&self) -> &[u8] {
            &self.0
        }
    }

    fn run() -> io::Result<String> {
        let data = metis_web::take_offline_data(PACKET_BYTES)?
            .ok_or_else(|| io::Error::other("missing scientific packet"))?;
        let (pixels, sample) = scientific::render(&data)?;
        let surface = CanvasSurface::from_current_document("offline-scientific-canvas")?;
        surface.present(&Frame(pixels))?;
        let value = sample
            .value
            .ok_or_else(|| io::Error::other("missing finite sample"))?;
        Ok(format!(
            "scientific:6x4;cell={},{},{value:.6}",
            sample.row, sample.column
        ))
    }

    #[wasm_bindgen::prelude::wasm_bindgen(start)]
    pub fn start() {
        if let Ok(document) = WebDocument::current()
            && let Some(status) = document.get_element_by_id("offline-data-status")
        {
            match run() {
                Ok(result) => status.set_text(&result),
                Err(error) => status.set_text(&format!("error:{error}")),
            }
        }
    }
}
