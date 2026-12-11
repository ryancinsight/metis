//! Standalone packaging for a trusted, self-contained wasm-bindgen page.

use crate::{Result, bounded_read, manifest};
use std::{
    fs,
    io::{BufWriter, Write},
    path::Path,
};

use super::absolute_output;

const MARKER: &str = "<!-- METIS_OFFLINE_MODULE -->";
const LOADER_ID: &str = "metis-offline-loader";
const MODULE_ID: &str = "metis-offline-module";
const DATA_ID: &str = "metis-offline-data";
const SHELL_LIMIT: u64 = 4 * 1024 * 1024;
const LOADER_LIMIT: u64 = 4 * 1024 * 1024;
const WASM_LIMIT: u64 = 64 * 1024 * 1024;
const DATA_LIMIT: usize = 64 * 1024 * 1024;
const WASM_HEADER: &[u8; 8] = b"\0asm\x01\0\0\0";
const BOOTSTRAP: &str = include_str!("offline-bootstrap.html");
// A multiple of three lets the shared padded encoder stream independently
// encoded chunks with padding only at the end of the complete payload.
const CHUNK: usize = 12 * 1024;

struct OfflinePage<'a> {
    before: &'a str,
    after: &'a str,
    loader: &'a [u8],
    module: &'a [u8],
    data: Option<&'a [u8]>,
}

impl<'a> OfflinePage<'a> {
    fn new(
        shell: &'a str,
        loader: &'a [u8],
        module: &'a [u8],
        data: Option<&'a [u8]>,
    ) -> Result<Self> {
        if u64::try_from(shell.len())? > SHELL_LIMIT
            || u64::try_from(loader.len())? > LOADER_LIMIT
            || u64::try_from(module.len())? > WASM_LIMIT
            || data.is_some_and(|bytes| bytes.len() > DATA_LIMIT)
        {
            return Err("offline page input exceeds its byte budget".into());
        }
        let (before, after) = shell
            .split_once(MARKER)
            .ok_or("offline template requires exactly one module marker")?;
        if after.contains(MARKER)
            || shell.contains(LOADER_ID)
            || shell.contains(MODULE_ID)
            || shell.contains(DATA_ID)
        {
            return Err("offline template contains duplicate markers or reserved IDs".into());
        }
        if std::str::from_utf8(loader)?.trim().is_empty() {
            return Err("generated loader is empty".into());
        }
        if !module.starts_with(WASM_HEADER) {
            return Err("offline module requires a version-one WebAssembly binary".into());
        }
        Ok(Self {
            before,
            after,
            loader,
            module,
            data,
        })
    }

    fn write(&self, output: &mut impl Write) -> Result<()> {
        output.write_all(self.before.as_bytes())?;
        write_payload(output, LOADER_ID, self.loader)?;
        write_payload(output, MODULE_ID, self.module)?;
        if let Some(data) = self.data {
            write_payload(output, DATA_ID, data)?;
        }
        output.write_all(BOOTSTRAP.as_bytes())?;
        output.write_all(self.after.as_bytes())?;
        Ok(())
    }
}

fn write_payload(output: &mut impl Write, id: &str, bytes: &[u8]) -> Result<()> {
    write!(
        output,
        "<script id=\"{id}\" type=\"application/octet-stream\">"
    )?;
    for chunk in bytes.chunks(CHUNK) {
        output.write_all(moirai_crypto::base64_encode(chunk).as_bytes())?;
    }
    output.write_all(b"</script>\n")?;
    Ok(())
}

fn source(path: &Path, limit: u64) -> Result<Vec<u8>> {
    let meta = fs::symlink_metadata(path)?;
    if !meta.is_file() || manifest::linked(&meta) {
        return Err("offline input must be a regular, unlinked file".into());
    }
    bounded_read::read_file(path, limit, "offline input exceeds its byte budget")
}

/// Package the explicitly selected template, generated loader and WASM binary.
///
/// This is an assembly boundary for trusted build inputs, not a JavaScript
/// bundler. The caller must provide a self-contained template and the single
/// generated module from the locked wasm-bindgen build. It does not discover
/// imports, inline external assets or validate arbitrary application code.
pub(crate) fn package(
    shell: &Path,
    loader: &Path,
    module: &Path,
    output: &Path,
    data: Option<&Path>,
) -> Result<()> {
    let shell = source(shell, SHELL_LIMIT)?;
    let loader = source(loader, LOADER_LIMIT)?;
    let module = source(module, WASM_LIMIT)?;
    let data = data
        .map(|path| {
            source(
                path,
                u64::try_from(DATA_LIMIT).expect("constant byte limit"),
            )
        })
        .transpose()?;
    let page = OfflinePage::new(
        std::str::from_utf8(&shell)?,
        &loader,
        &module,
        data.as_deref(),
    )?;
    let output = absolute_output(output)?;
    let file = fs::File::options()
        .create_new(true)
        .write(true)
        .open(output)?;
    let mut writer = BufWriter::new(file);
    page.write(&mut writer)?;
    writer.flush()?;
    writer.get_ref().sync_all()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHELL: &str = "<!doctype html><body><!-- METIS_OFFLINE_MODULE --></body>";

    fn payload<'a>(document: &'a str, id: &str) -> &'a str {
        let marker = format!("<script id=\"{id}\" type=\"application/octet-stream\">");
        document
            .split_once(&marker)
            .expect("payload")
            .1
            .split_once("</script>")
            .expect("payload close")
            .0
    }

    #[test]
    fn canonical_embedded_bytes_and_explicit_initialization() {
        let loader = b"export default () => '</script>';";
        let page = OfflinePage::new(SHELL, loader, WASM_HEADER, None).expect("page");
        let mut bytes = Vec::new();
        page.write(&mut bytes).expect("write");
        let document = String::from_utf8(bytes).expect("UTF-8");
        assert!(document.starts_with("<!doctype html><body>"));
        assert!(document.ends_with("</body>"));
        assert!(!document.contains(MARKER));
        assert!(!document.contains("export default () =>"));
        assert_eq!(payload(&document, MODULE_ID), "AGFzbQEAAAA=");
        assert_eq!(
            moirai_crypto::base64_decode(payload(&document, LOADER_ID).as_bytes())
                .expect("loader bytes"),
            loader
        );
        assert!(document.contains("await init({module_or_path: bytes})"));
        assert!(document.contains("data:application/javascript;base64,"));
    }

    #[test]
    fn optional_binary_payload_is_exact_and_stays_separate_from_the_loader() {
        let data = b"IRIS-HM\x01\x03\0\0\0\x02\0\0\0</script>\xff";
        let page = OfflinePage::new(SHELL, b"export default null;", WASM_HEADER, Some(data))
            .expect("page");
        let mut bytes = Vec::new();
        page.write(&mut bytes).expect("write");
        let document = String::from_utf8(bytes).expect("document");
        assert_eq!(
            moirai_crypto::base64_decode(payload(&document, DATA_ID).as_bytes()).expect("data"),
            data
        );
        assert!(!document.contains("IRIS-HM"));
        let data_position = document.find(DATA_ID).expect("data node");
        let start_position = document.find("await init(").expect("bootstrap");
        assert!(data_position < start_position);
        assert!(
            OfflinePage::new(
                "<div id=\"metis-offline-data\"></div><!-- METIS_OFFLINE_MODULE -->",
                b"export default null;",
                WASM_HEADER,
                None,
            )
            .is_err()
        );
    }

    #[test]
    fn chunk_boundaries_keep_the_complete_payload_canonical() {
        for tail in 0..3 {
            let input = vec![0x5a; CHUNK * 2 + tail];
            let mut output = Vec::new();
            write_payload(&mut output, MODULE_ID, &input).expect("write");
            let document = String::from_utf8(output).expect("document");
            let encoded = payload(&document, MODULE_ID);
            assert_eq!(encoded, moirai_crypto::base64_encode(&input));
            assert_eq!(
                moirai_crypto::base64_decode(encoded.as_bytes()).expect("decoded"),
                input
            );
        }
    }

    #[test]
    fn malformed_templates_and_modules_are_rejected_before_writing() {
        for shell in [
            "<body></body>",
            "<!-- METIS_OFFLINE_MODULE --><!-- METIS_OFFLINE_MODULE -->",
            "<div id=\"metis-offline-module\"></div><!-- METIS_OFFLINE_MODULE -->",
        ] {
            assert!(OfflinePage::new(shell, b"export default null;", WASM_HEADER, None).is_err());
        }
        assert!(OfflinePage::new(SHELL, b"", WASM_HEADER, None).is_err());
        assert!(OfflinePage::new(SHELL, &[255], WASM_HEADER, None).is_err());
        assert!(OfflinePage::new(SHELL, b"export default null;", b"not wasm", None).is_err());
        assert!(OfflinePage::new(SHELL, b"export default null;", &WASM_HEADER[..7], None).is_err());
    }

    #[test]
    fn output_is_create_new_and_input_validation_precedes_creation() {
        let dir = std::env::temp_dir()
            .canonicalize()
            .expect("canonical test parent")
            .join(format!("metis-offline-{}", std::process::id()));
        fs::create_dir(&dir).expect("test directory");
        let shell = dir.join("shell.html");
        let loader = dir.join("loader.js");
        let module = dir.join("module.wasm");
        let output = dir.join("page.html");
        fs::write(&shell, SHELL).expect("template");
        fs::write(&loader, b"export default null;").expect("loader");
        fs::write(&module, b"invalid").expect("invalid module");
        assert!(package(&shell, &loader, &module, &output, None).is_err());
        assert!(!output.exists());
        fs::write(&module, WASM_HEADER).expect("module");
        package(&shell, &loader, &module, &output, None).expect("package");
        let previous = fs::read(&output).expect("document");
        assert!(package(&shell, &loader, &module, &output, None).is_err());
        assert_eq!(fs::read(&output).expect("unchanged"), previous);
        fs::remove_dir_all(dir).expect("cleanup");
    }
}
