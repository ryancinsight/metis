//! The freedesktop.org desktop entry that launches a Linux package.

use crate::manifest::Application;

pub(super) fn desktop_entry(application: &Application, entry: &str, icon: &str) -> String {
    let mut output = format!(
        "[Desktop Entry]\nVersion=1.0\nType=Application\nName={}\nComment={} application\nExec=/usr/bin/{}",
        desktop_escape(&application.name),
        desktop_escape(&application.name),
        desktop_word(entry),
    );
    for argument in &application.arguments {
        output.push(' ');
        output.push_str(&desktop_word(argument));
    }
    let mime_types: Vec<String> = super::url_schemes::desktop_mime_types(application)
        .chain(super::file_associations::desktop_mime_types(application).map(str::to_owned))
        .collect();
    if !mime_types.is_empty() {
        // `%u` receives the clicked link or the opened document.
        output.push_str(" %u");
    }
    output.push_str("\nTerminal=false\n");
    if !mime_types.is_empty() {
        output.push_str("MimeType=");
        for mime_type in &mime_types {
            output.push_str(mime_type);
            output.push(';');
        }
        output.push('\n');
    }
    output.push_str("Icon=/");
    output.push_str(&desktop_icon(icon));
    output.push('\n');
    output.push_str("Categories=Utility;\n");
    output
}

pub(crate) use metis_core::command_line::desktop_exec_word as desktop_word;

pub(crate) fn desktop_icon(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '\\' => escaped.push_str("\\\\"),
            ' ' => escaped.push_str("\\s"),
            '\t' => escaped.push_str("\\t"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            ';' => escaped.push_str("\\;"),
            _ => escaped.push(character),
        }
    }
    escaped
}

fn desktop_escape(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}
