//! Give target crates deterministic disambiguators in one isolated page build.
//! See crates/metis-webview-page/README.md for the identity and cache boundary.
use std::env;
use std::ffi::OsString;
use std::io::{self, ErrorKind};
use std::process::{Command, ExitCode};

fn target_identity(args: &mut [OsString]) -> io::Result<()> {
    let values = |flag: &str| {
        args.windows(2)
            .filter(|pair| pair[0] == flag)
            .map(|pair| pair[1].as_os_str())
            .collect::<Vec<_>>()
    };
    // Host tools (including proc macros), rustc probes and dependency
    // filenames retain Cargo's own identities.
    if !values("--target")
        .iter()
        .any(|t| *t == "wasm32-unknown-unknown")
        || !args
            .iter()
            .any(|arg| arg == "--emit" || arg.as_encoded_bytes().starts_with(b"--emit="))
    {
        return Ok(());
    }
    let invalid = |message| io::Error::new(ErrorKind::InvalidInput, message);
    let name = env::var("CARGO_PKG_NAME").map_err(|_| invalid("missing package name"))?;
    let version = env::var("CARGO_PKG_VERSION").map_err(|_| invalid("missing package version"))?;
    let package = format!("{name}@{version}");
    if env!("METIS_AMBIGUOUS_PACKAGES")
        .split_whitespace()
        .any(|p| p == package)
    {
        return Err(invalid("ambiguous source for a WebView2 target package"));
    }
    let names = values("--crate-name");
    let kinds = values("--crate-type");
    if names.len() != 1 || kinds.is_empty() {
        return Err(invalid("missing WebView2 target identity"));
    }
    let mut cfg = values("--cfg");
    cfg.sort_unstable();
    let identity = format!("metadata={package}/{names:?}/{kinds:?}/{cfg:?}");
    let mut positions = args.windows(2).enumerate().filter_map(|(index, pair)| {
        (pair[0] == "-C" && pair[1].as_encoded_bytes().starts_with(b"metadata="))
            .then_some(index + 1)
    });
    let position = positions
        .next()
        .ok_or_else(|| invalid("missing Cargo target metadata"))?;
    if positions.next().is_some() {
        return Err(invalid("multiple Cargo target identities"));
    }
    args[position] = identity.into();
    Ok(())
}

fn main() -> io::Result<ExitCode> {
    let mut args: Vec<_> = env::args_os().skip(1).collect();
    target_identity(&mut args)?;
    if let Some(wrapper) = env::var_os("METIS_INNER_WRAPPER") {
        args.insert(0, wrapper);
    }
    let status = Command::new(&args[0]).args(&args[1..]).status()?;
    Ok(if status.success() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
