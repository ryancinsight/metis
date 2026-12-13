#![doc = include_str!("../README.md")]
#![deny(missing_docs)]

mod backend;
mod entropy;
mod frontend;
mod invocation;

use invocation::{Invocation, USAGE};

const WEBVIEW_REQUIREMENT: &str = if cfg!(feature = "webview2") {
    "the WebView2 role requires Windows"
} else {
    "WebView2 is disabled in this build. On Windows, enable the webview2 feature."
};

fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            std::process::ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    // The application reporter is a non-hot error type-erasure boundary.
    // Select the child before constructing any parent authority or secret state.
    match Invocation::parse(std::env::args_os().skip(1))? {
        Invocation::Backend(inputs) => backend::run(inputs),
        Invocation::NativeDrive {
            target,
            plan,
            inputs,
        } => backend::run_drive(target, plan, inputs),
        Invocation::NativeDriveFrontend {
            target,
            steps,
            inputs,
        } => frontend::native::drive::run(target, &steps, inputs),
        Invocation::NativeWindow(inputs) => backend::run_native(inputs),
        Invocation::Frontend(inputs) => frontend::run(inputs),
        Invocation::NativeFrontend(inputs) => frontend::run_native(inputs),
        Invocation::WebView(page, inputs) => backend::run_webview(page, inputs),
        Invocation::WebViewFrontend(page, inputs) => frontend::run_webview(page, inputs),
        Invocation::SemanticCapture { output, inputs } => {
            frontend::run_semantic_capture(&output, inputs)
        }
        Invocation::BrowserService {
            origin,
            port,
            principal,
            response_delay,
        } => backend::run_browser_service(&origin, port, principal, response_delay),
        Invocation::HttpService {
            origin,
            port,
            principal,
            response_delay,
        } => backend::run_http_service(&origin, port, principal, response_delay),
        Invocation::Help => {
            println!("{USAGE}");
            Ok(())
        }
    }
}
