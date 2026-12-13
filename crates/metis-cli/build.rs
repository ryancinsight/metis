//! Brand the CLI that hosts a browser project in the Windows dev window.
use std::{env, fs, path::PathBuf};

#[path = "src/manifest/icon/resource.rs"]
mod resource;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> Result<()> {
    const MARK: &str = "../../examples/browser/assets/metis-mark.ico";
    println!("cargo:rerun-if-changed={MARK}");
    if env::var("CARGO_CFG_TARGET_OS")? == "windows" && env::var("CARGO_CFG_TARGET_ENV")? == "msvc"
    {
        let out = PathBuf::from(env::var_os("OUT_DIR").ok_or("Cargo output directory missing")?);
        let res = out.join("metis.res");
        fs::write(&res, resource::directory(&fs::read(MARK)?)?.encode()?)?;
        println!("cargo:rustc-link-arg-bin=metis={}", res.display());
        println!("cargo:rustc-link-arg-tests={}", res.display());
    }
    Ok(())
}
