//! Optional Authenticode for staged artifacts. Only an explicit invocation
//! selects a certificate. A project manifest cannot request use of a key.
//! <https://learn.microsoft.com/windows/win32/seccrypto/signtool>
use crate::{Result, process};
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
    time::Duration,
};

pub(crate) struct Signer {
    tool: PathBuf,
    thumbprint: OsString,
}

/// Strip an optional trailing selector before interpreting positional paths.
/// Reject an incomplete request even when it could parse as a file name.
pub(crate) fn arguments(args: &[OsString]) -> Result<(&[OsString], Option<Signer>)> {
    if args
        .iter()
        .any(|arg| arg.as_encoded_bytes().starts_with(b"--sign="))
    {
        return Err("use --sign followed by the certificate thumbprint".into());
    }
    let Some(index) = args.iter().position(|arg| arg == "--sign") else {
        return Ok((args, None));
    };
    let [selector] = &args[index + 1..] else {
        return Err("--sign requires exactly one trailing certificate thumbprint".into());
    };
    let thumbprint = selector
        .to_str()
        .filter(|value| value.len() == 40 && value.bytes().all(|byte| byte.is_ascii_hexdigit()))
        .ok_or("--sign requires 40 hexadecimal characters for a certificate thumbprint")?;
    if !cfg!(windows) {
        return Err("Authenticode signing requires Windows".into());
    }
    let tool = process::tool("signtool")?;
    if !tool.is_absolute() {
        return Err("use an absolute Windows SDK directory on PATH for signtool.exe".into());
    }
    Ok((
        &args[..index],
        Some(Signer {
            tool,
            thumbprint: thumbprint.into(),
        }),
    ))
}

impl Signer {
    /// The SHA-1 thumbprint is the Windows certificate store identifier.
    /// The content digest is SHA-256. Verification uses the host's standard
    /// Authenticode policy, including chain trust. No trust stores are changed.
    pub(super) fn sign_and_verify(&self, path: &Path) -> Result<()> {
        let target = path.as_os_str();
        let sign = [
            "sign".into(),
            "/q".into(),
            "/fd".into(),
            "SHA256".into(),
            "/sha1".into(),
            self.thumbprint.clone(),
            target.to_owned(),
        ];
        let verify = [
            "verify".into(),
            "/q".into(),
            "/pa".into(),
            "/all".into(),
            target.to_owned(),
        ];
        for args in [&sign[..], &verify[..]] {
            process::run(&self.tool, args, Duration::from_mins(1)).map_err(|error| {
                format!(
                    "Authenticode {} failed for {}: {error}",
                    args[0].to_string_lossy(),
                    path.display()
                )
            })?;
        }
        Ok(())
    }
}
