//! Offline payload fixture using the generic Métis host handoff.

#[cfg(target_arch = "wasm32")]
mod browser {
    use moirai_pal::wasm::WebDocument;
    use std::{fmt::Write, io};

    fn run() -> io::Result<String> {
        let data = metis_web::take_offline_data(104)?
            .ok_or_else(|| io::Error::other("missing embedded payload"))?;
        if data.len() != 104 || metis_web::take_offline_data(104)?.is_some() {
            return Err(io::Error::other(
                "payload length or take-once contract differs",
            ));
        }
        let mut output = format!("data:{}:", data.len());
        for byte in moirai_crypto::sha256(&data) {
            write!(output, "{byte:02x}").expect("String formatting cannot fail");
        }
        Ok(output)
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
