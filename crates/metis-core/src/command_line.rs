//! Command lines written for launchers that the operating system parses.
//!
//! Installers, shortcuts and login items each store a program and its
//! arguments as one string that another parser splits again. These encoders
//! are the single implementation of each platform's quoting rules, so an
//! argument reaches the program exactly as given.

/// Quotes one argument under the Microsoft C runtime rules.
///
/// The result is always quoted, so empty arguments and arguments with spaces
/// survive; backslashes are doubled only where they precede a quote.
/// See [Parsing C command-line arguments](https://learn.microsoft.com/en-us/cpp/c-language/parsing-c-command-line-arguments).
#[must_use]
pub fn windows_argument(argument: &str) -> String {
    let mut encoded = String::with_capacity(argument.len() + 2);
    encoded.push('"');
    let mut backslashes = 0;
    for character in argument.chars() {
        if character == '\\' {
            backslashes += 1;
            continue;
        }
        let escapes = if character == '"' {
            backslashes * 2 + 1
        } else {
            backslashes
        };
        encoded.extend(std::iter::repeat_n('\\', escapes));
        encoded.push(character);
        backslashes = 0;
    }
    encoded.extend(std::iter::repeat_n('\\', backslashes * 2));
    encoded.push('"');
    encoded
}

/// Joins a program and its arguments into one Windows command line.
#[must_use]
pub fn windows_command_line<I, S>(program: &str, arguments: I) -> String
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut line = windows_argument(program);
    for argument in arguments {
        line.push(' ');
        line.push_str(&windows_argument(argument.as_ref()));
    }
    line
}

/// Quotes one word of a freedesktop.org desktop entry `Exec` key.
///
/// Words with spaces, controls or reserved characters are quoted, and `\`,
/// `"`, `` ` `` and `$` are escaped inside the quotes; `%` doubles so the
/// launcher does not read it as a field code.
#[must_use]
pub fn desktop_exec_word(value: &str) -> String {
    // Exec quoting is decoded after the Desktop Entry string escapes.
    // Each backslash introduced by Exec therefore needs a second one.
    let quoted = value.is_empty()
        || value
            .chars()
            .any(|ch| ch.is_ascii_control() || " \"'\\><~|&;$*?#()%`".contains(ch));
    if !quoted {
        return value.to_owned();
    }
    let mut escaped = String::with_capacity(value.len() + 2);
    escaped.push('"');
    for character in value.chars() {
        match character {
            '\\' => escaped.push_str(r"\\\\"),
            '"' | '`' | '$' => {
                escaped.push_str(r"\\");
                escaped.push(character);
            }
            '\n' => escaped.push_str(r"\n"),
            '\t' => escaped.push_str(r"\t"),
            '\r' => escaped.push_str(r"\r"),
            '%' => escaped.push_str("%%"),
            _ => escaped.push(character),
        }
    }
    escaped.push('"');
    escaped
}

#[cfg(test)]
mod tests {
    use super::{desktop_exec_word, windows_argument, windows_command_line};

    #[test]
    fn windows_arguments_follow_the_crt_rules() {
        assert_eq!(windows_argument(""), "\"\"");
        assert_eq!(windows_argument("a b"), "\"a b\"");
        assert_eq!(windows_argument("ab\"c"), "\"ab\\\"c\"");
        assert_eq!(windows_argument("C:\\folder\\"), "\"C:\\folder\\\\\"");
        assert_eq!(windows_argument("a\\\\b"), "\"a\\\\b\"");
        assert_eq!(
            windows_command_line("C:\\App\\app.exe", ["--minimized", ""]),
            "\"C:\\App\\app.exe\" \"--minimized\" \"\""
        );
    }

    #[test]
    fn desktop_words_escape_reserved_characters() {
        let _trace = tracing::subscriber::set_default(
            tracing_subscriber::fmt()
                .with_test_writer()
                .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
                .finish(),
        );
        let reserved = tracing::info_span!("arrange").in_scope(|| "'><~|&;*?#()");
        for symbol in reserved.chars() {
            let word = format!("a{symbol}b");
            let escaped = tracing::info_span!("act").in_scope(|| desktop_exec_word(&word));
            tracing::info_span!("assert").in_scope(|| assert_eq!(escaped, format!("\"{word}\"")));
        }
        assert_eq!(desktop_exec_word(r"a\b"), r#""a\\\\b""#);
        assert_eq!(desktop_exec_word("a\"b"), r#""a\\"b""#);
        assert_eq!(desktop_exec_word("a\tb\nc\rd"), r#""a\tb\nc\rd""#);
        assert_eq!(desktop_exec_word("plain"), "plain");
        assert_eq!(desktop_exec_word(""), "\"\"");
        assert_eq!(desktop_exec_word("a b"), "\"a b\"");
        assert_eq!(desktop_exec_word("$HOME"), "\"\\\\$HOME\"");
        assert_eq!(desktop_exec_word("a%b"), "\"a%%b\"");
        assert_eq!(desktop_exec_word("a`b"), "\"a\\\\`b\"");
    }
}
