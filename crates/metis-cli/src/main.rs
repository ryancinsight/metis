//! Build and distribute applications from a single validated manifest.
mod apple;
mod bounded_read;
mod branding;
mod build;
mod commands;
mod dev;
mod init;
mod manifest;
mod prepare;
mod process;
mod serve;
mod tree;
#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "Native Windows Installer ABI is isolated behind checked RAII handles"
)]
mod windows;

use manifest::{Application, DEFAULT_MANIFEST, Manifest};
use std::{ffi::OsString, path::Path};

/// The CLI's cold error-reporting boundary preserves concrete source errors.
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.is_empty() || args.as_slice() == ["--help"] || args.as_slice() == ["-h"] {
        print!("{}", commands::help());
        return Ok(());
    }
    match args.first().and_then(|value| value.to_str()) {
        Some("init") => {
            if args.len() != 2 {
                return Err(usage_error("init requires exactly one DIRECTORY"));
            }
            init::create(Path::new(&args[1]))
        }
        Some("dev") => dev::run(&args),
        Some("apple") => apple::run(&args[1..]),
        Some("completions") => {
            if args.len() != 2 {
                return Err(usage_error("completions requires exactly one SHELL"));
            }
            let shell = args[1]
                .to_str()
                .ok_or("completion shell must be valid Unicode")?;
            print!("{}", commands::completions(shell)?);
            Ok(())
        }
        Some("install") => {
            let [_, archive, prefix] = args.as_slice() else {
                return Err(usage_error("install requires ARCHIVE and PREFIX"));
            };
            build::install(Path::new(archive), Path::new(prefix))
        }
        Some("uninstall") => {
            let [_, application_id, prefix] = args.as_slice() else {
                return Err(usage_error("uninstall requires APPLICATION_ID and PREFIX"));
            };
            let application_id = application_id
                .to_str()
                .ok_or("application identity must be valid Unicode")?;
            build::uninstall(application_id, Path::new(prefix))
        }
        Some("build") => build_command(&args[1..]),
        Some("pack-offline") => pack_offline(&args),
        Some("prepare") => {
            let [_, manifest, output] = args.as_slice() else {
                return Err(usage_error("prepare requires MANIFEST and OUTPUT"));
            };
            prepare::run(Path::new(manifest), Path::new(output))
        }
        Some("package") => {
            let (paths, signer) = build::signing::arguments(&args[1..])?;
            let [input, output] = paths else {
                return Err(usage_error("package requires MANIFEST and OUTPUT"));
            };
            let (application, root) = Application::read(Path::new(input))?;
            build::application(
                &application,
                &root,
                Path::new(output),
                build::OutputKind::Installer,
                signer.as_ref(),
            )
        }
        Some("serve") => {
            let (manifest, port) = serve_arguments(&args[1..])?;
            let (Manifest::Web(application), root) = Manifest::read(manifest)? else {
                return Err(
                    "serve requires a browser application manifest; run a native one with metis dev"
                        .into(),
                );
            };
            let served = build::web::application(&application, &root, None)?;
            serve::serve(serve::Site::load(&served)?, &application.name, port)
        }
        _ => Err(usage_error("unknown command")),
    }
}

fn build_command(args: &[OsString]) -> Result<()> {
    let (paths, signer) = build::signing::arguments(args)?;
    let (manifest, output) = match paths {
        [] => (Path::new(DEFAULT_MANIFEST), None),
        [manifest] => (Path::new(manifest), None),
        [manifest, output] => (Path::new(manifest), Some(Path::new(output))),
        _ => return Err(usage_error("build takes at most MANIFEST and OUTPUT")),
    };
    match Manifest::read(manifest)? {
        (Manifest::Native(application), root) => {
            let output = output
                .ok_or_else(|| usage_error("building a native application requires OUTPUT"))?;
            build::application(
                &application,
                &root,
                output,
                build::OutputKind::Portable,
                signer.as_ref(),
            )
        }
        (Manifest::Web(application), root) => {
            if signer.is_some() {
                return Err(usage_error("--sign requires a native application"));
            }
            let served = build::web::application(&application, &root, output)?;
            println!("{}", served.display());
            Ok(())
        }
    }
}

fn pack_offline(args: &[OsString]) -> Result<()> {
    let (shell, loader, module, output, data) = match args {
        [_, shell, loader, module, output] => (shell, loader, module, output, None),
        [_, shell, loader, module, output, flag, data] if flag == "--data" => {
            (shell, loader, module, output, Some(Path::new(data)))
        }
        _ => {
            return Err(usage_error(
                "pack-offline requires SHELL LOADER WASM OUTPUT [--data DATA]",
            ));
        }
    };
    build::offline::package(
        Path::new(shell),
        Path::new(loader),
        Path::new(module),
        Path::new(output),
        data,
    )
}

/// `serve [MANIFEST] [--port PORT]`, defaulting to `./metis.json` on port 1420.
fn serve_arguments(args: &[OsString]) -> Result<(&Path, u16)> {
    let mut manifest = None;
    let mut port = None;
    let mut rest = args.iter();
    while let Some(argument) = rest.next() {
        if argument.to_str() == Some("--port") {
            let value = rest
                .next()
                .and_then(|value| value.to_str())
                .and_then(|value| value.parse::<u16>().ok())
                .ok_or_else(|| usage_error("--port requires a number from 0 to 65535"))?;
            if port.replace(value).is_some() {
                return Err(usage_error("serve accepts one --port"));
            }
        } else if manifest.replace(Path::new(argument)).is_some() {
            return Err(usage_error("serve accepts one MANIFEST"));
        }
    }
    Ok((
        manifest.unwrap_or(Path::new(DEFAULT_MANIFEST)),
        port.unwrap_or(serve::DEFAULT_PORT),
    ))
}

fn usage_error(message: &str) -> Box<dyn std::error::Error> {
    std::io::Error::new(
        std::io::ErrorKind::InvalidInput,
        format!("{message}\n\n{}", commands::help()),
    )
    .into()
}
