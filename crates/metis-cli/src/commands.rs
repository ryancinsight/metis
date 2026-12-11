//! Command descriptions shared by help and shell completion output.

use crate::Result;

struct Command {
    name: &'static str,
    usage: &'static str,
    summary: &'static str,
    options: &'static [&'static str],
}

const COMMANDS: &[Command] = &[
    Command {
        name: "apple",
        usage: "apple build|run [MANIFEST] [--target macos|ios|ios-simulator] [--output DIR] [--device ID]",
        summary: "Build or run the shared frontend in an installed Apple WebView application",
        options: &["--target", "--output", "--device"],
    },
    Command {
        name: "init",
        usage: "init DIRECTORY",
        summary: "Create a new Cargo application and metis.json",
        options: &[],
    },
    Command {
        name: "dev",
        usage: "dev [MANIFEST] [--once|--watch]",
        summary: "Build, run and reload an application during development",
        options: &["--once", "--watch"],
    },
    Command {
        name: "build",
        usage: "build [MANIFEST] [OUTPUT] [--sign THUMBPRINT]",
        summary: "Build a portable or browser application",
        options: &["--sign"],
    },
    Command {
        name: "serve",
        usage: "serve [MANIFEST] [--port PORT]",
        summary: "Build a browser application and serve it locally",
        options: &["--port"],
    },
    Command {
        name: "package",
        usage: "package MANIFEST OUTPUT [--sign THUMBPRINT]",
        summary: "Build a portable application and host package",
        options: &["--sign"],
    },
    Command {
        name: "pack-offline",
        usage: "pack-offline SHELL LOADER WASM OUTPUT [--data DATA]",
        summary: "Embed a trusted single-module WASM page and optional binary payload",
        options: &["--data"],
    },
    Command {
        name: "prepare",
        usage: "prepare MANIFEST OUTPUT",
        summary: "Build the embedded WASM page module and record its canonical inventory",
        options: &[],
    },
    Command {
        name: "install",
        usage: "install ARCHIVE PREFIX",
        summary: "Install a Linux USTAR package below a prefix",
        options: &[],
    },
    Command {
        name: "uninstall",
        usage: "uninstall APPLICATION_ID PREFIX",
        summary: "Remove a Linux package installation",
        options: &[],
    },
    Command {
        name: "completions",
        usage: "completions SHELL",
        summary: "Generate a shell completion script",
        options: &[],
    },
];

/// Renders the command reference shown by `metis --help`.
pub(crate) fn help() -> String {
    let mut output = String::from(
        "Métis application tooling\n\nUsage:\n  metis <COMMAND> [ARGS]\n\nCommands:\n",
    );
    for command in COMMANDS {
        output.push_str("  ");
        output.push_str(command.usage);
        output.push_str("  ");
        output.push_str(command.summary);
        output.push('\n');
    }
    output.push_str(
        "\nOptions:\n  -h, --help                       Show this help\n\nMANIFEST is a versioned metis.json file, ./metis.json when omitted.\nA native build's OUTPUT is required and must not exist.\nPortable builds use the host Cargo target; `package` emits a Windows x64 MSI,\nmacOS `.app` bundle or Linux USTAR archive on the matching host. Builds use\nCargo --locked and compiler artifact messages.\nOn Windows, --sign selects a current-user code-signing certificate by thumbprint\nand requires the SDK SignTool to sign and verify native executables and the MSI.\nOn Linux, install maps the archive usr tree below an absolute PREFIX and\nrewrites its desktop entry; uninstall removes only unchanged package files.\nApple macOS/simulator bundles receive ad-hoc signatures; iOS device bundles\nrequire owner provisioning. No publication is performed. `dev --watch` reloads after source or\nresource changes and never runs an artifact from a failed build.\nA manifest with a `frontend` is a browser application: build compiles its\npackage to WebAssembly, generates the loader with the wasm-bindgen CLI\nmatching the locked crate (WASM_BINDGEN overrides PATH) and stages the page\nin OUTPUT/app, OUTPUT defaulting to dist beside the manifest. serve builds,\nthen serves that page on 127.0.0.1 port 1420 until interrupted. On Windows and\nmacOS, dev opens the system WebView; with --watch a source\nchange rebuilds and reloads or reopens the window.\nSee the distribution manual for installation and target limits.\n",
    );
    output
}

/// Generates a completion script from the same command table as [`help`].
pub(crate) fn completions(shell: &str) -> Result<String> {
    match shell.to_ascii_lowercase().as_str() {
        "bash" => Ok(bash()),
        "fish" => Ok(fish()),
        "powershell" | "pwsh" => Ok(powershell()),
        "zsh" => Ok(zsh()),
        _ => {
            Err(format!("unsupported shell {shell:?}; choose bash, fish, powershell or zsh").into())
        }
    }
}

fn command_names(separator: &str) -> String {
    COMMANDS
        .iter()
        .map(|command| format!("'{}'", command.name))
        .collect::<Vec<_>>()
        .join(separator)
}

fn option_names(separator: &str) -> String {
    COMMANDS
        .iter()
        .flat_map(|command| command.options.iter().copied())
        .chain(["-h", "--help"])
        .map(|option| format!("'{option}'"))
        .collect::<Vec<_>>()
        .join(separator)
}

fn bash() -> String {
    format!(
        "_metis() {{\n  local cur prev\n  cur=\"${{COMP_WORDS[COMP_CWORD]}}\"\n  prev=\"${{COMP_WORDS[COMP_CWORD-1]}}\"\n  local commands=({})\n  local options=({})\n  if [[ $COMP_CWORD -eq 1 ]]; then\n    COMPREPLY=( $(compgen -W \"${{commands[*]}}\" -- \"$cur\") )\n  elif [[ $cur == -* ]]; then\n    COMPREPLY=( $(compgen -W \"${{options[*]}}\" -- \"$cur\") )\n  elif [[ $prev == completions ]]; then\n    COMPREPLY=( $(compgen -W \"bash fish powershell zsh\" -- \"$cur\") )\n  fi\n}}\ncomplete -F _metis metis\n",
        command_names(" "),
        option_names(" ")
    )
}

fn fish() -> String {
    let commands = COMMANDS
        .iter()
        .map(|command| {
            format!(
                "complete -c metis -n '__fish_use_subcommand' -a {} -d '{}'",
                command.name, command.summary
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "{commands}\ncomplete -c metis -n '__fish_seen_subcommand_from completions' -a 'bash fish powershell zsh'\ncomplete -c metis -l help -s h -d 'Show this help'\ncomplete -c metis -n '__fish_seen_subcommand_from dev' -l once -d 'Run one build and exit'\ncomplete -c metis -n '__fish_seen_subcommand_from dev' -l watch -d 'Reload on source or resource changes'\ncomplete -c metis -n '__fish_seen_subcommand_from build package' -l sign -r -d 'Sign with a Windows certificate thumbprint'\ncomplete -c metis -n '__fish_seen_subcommand_from serve' -l port -d 'Loopback port, 1420 by default'\n"
    )
}

fn powershell() -> String {
    format!(
        "Register-ArgumentCompleter -Native -CommandName metis -ScriptBlock {{\n  param($wordToComplete, $commandAst, $cursorPosition)\n  $commands = @({})\n  $options = @({})\n  if ($commandAst.CommandElements.Count -eq 1 -or ($commandAst.CommandElements.Count -eq 2 -and $cursorPosition -le $commandAst.CommandElements[1].Extent.EndOffset)) {{\n    $commands | Where-Object {{ $_ -like \"$wordToComplete*\" }} | ForEach-Object {{ [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_) }}\n  }} elseif ($wordToComplete.StartsWith('-')) {{\n    $options | Where-Object {{ $_ -like \"$wordToComplete*\" }} | ForEach-Object {{ [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterName', $_) }}\n  }} elseif ($commandAst.CommandElements[1].Value -eq 'completions') {{\n    'bash','fish','powershell','zsh' | Where-Object {{ $_ -like \"$wordToComplete*\" }}\n  }}\n}}\n",
        command_names(", "),
        option_names(", ")
    )
}

fn zsh() -> String {
    let commands = COMMANDS
        .iter()
        .map(|command| {
            let summary = command
                .summary
                .replace('\\', r"\\")
                .replace(':', r"\:")
                .replace('\'', r"'\''");
            format!("    '{}:{summary}'", command.name)
        })
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "#compdef metis\n_metis() {{\n  local -a entries\n  entries=(\n{commands}\n  )\n  _describe 'command' entries\n}}\nif [[ $ZSH_EVAL_CONTEXT == *:file ]]; then\n  compdef _metis metis\nelse\n  _metis \"$@\"\nfi\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn help_and_completions_share_every_command() {
        let help = help();
        for command in COMMANDS {
            assert!(help.contains(command.name));
        }
        for shell in ["bash", "fish", "powershell", "zsh"] {
            let completion = completions(shell).expect("known shell");
            for command in COMMANDS {
                assert!(
                    completion.contains(command.name),
                    "{shell}: {}",
                    command.name
                );
            }
        }
    }

    #[test]
    fn completion_dialects_preserve_arrays_and_descriptions() {
        let _trace = tracing::subscriber::set_default(
            tracing_subscriber::fmt()
                .with_test_writer()
                .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
                .finish(),
        );
        let table = tracing::info_span!("arrange").in_scope(|| COMMANDS);
        let (zsh, ps) = tracing::info_span!("act").in_scope(|| (zsh(), powershell()));
        let _assert = tracing::info_span!("assert").entered();
        assert!(zsh.contains("$ZSH_EVAL_CONTEXT == *:file"));
        for entry in table {
            assert!(zsh.contains(&format!("'{}:{}'", entry.name, entry.summary)));
        }
        assert!(ps.contains("'apple', 'init'"));
        assert!(ps.contains("'--target', '--output'"));
        assert!(ps.contains(" -Native "));
        assert_eq!(ps.matches("'--help'").count(), 1);
        assert_eq!(ps.matches("'-h'").count(), 1);
    }

    #[test]
    fn unknown_completion_shell_is_typed_as_an_error() {
        assert!(completions("tcsh").is_err());
    }
}
