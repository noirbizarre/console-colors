//! The precedence policy.

use crate::choice::recorded;
use crate::{ColorChoice, ColorLevel, ColorSupport, Context, Source, Stream};

#[cfg(test)]
mod tests;

/// Detects the color support of stdout.
///
/// On Windows, a result with color [enables ANSI sequences](crate#windows) in the console of stdout.
/// The environment and the [recorded choice](crate::set_color_choice) are read on every call.
/// Store the result when it is needed often, after recording the choice:
///
/// ```
/// use std::sync::LazyLock;
///
/// use console_colors::ColorSupport;
///
/// static COLORS: LazyLock<ColorSupport> = LazyLock::new(console_colors::detect);
///
/// if COLORS.has_color() {
///     // Style the output with the terminal library of your choice.
/// }
/// ```
#[must_use]
pub fn detect() -> ColorSupport {
    detect_stream(Stream::Stdout)
}

/// Detects the color support of stdout or stderr.
///
/// Each stream is checked separately, because one can be redirected while the other is not.
/// On Windows, a result with color [enables ANSI sequences](crate#windows) in the console of the stream.
///
/// ```
/// use console_colors::{Stream, detect_stream};
///
/// let errors = detect_stream(Stream::Stderr);
/// eprintln!("stderr color level: {:?}", errors.level());
/// ```
#[must_use]
pub fn detect_stream(stream: Stream) -> ColorSupport {
    detect_stream_with_choice(stream, recorded())
}

/// Detects the color support of stdout or stderr, with a [`ColorChoice`] for this call only.
///
/// The choice replaces the [recorded choice](crate::set_color_choice), which does not change.
/// It suits a setting that applies to one output, such as a color option of a library.
/// [`Auto`](ColorChoice::Auto) also replaces a recorded `Always` or `Never`,
/// so call [`detect_stream`] when there is no such setting.
///
/// On Windows, a result with color [enables ANSI sequences](crate#windows) in the console of the stream,
/// including when `choice` forces color despite `NO_COLOR`.
///
/// ```
/// use console_colors::{ColorChoice, Stream, detect_stream_with_choice};
///
/// let errors = detect_stream_with_choice(Stream::Stderr, ColorChoice::Always);
/// assert!(errors.has_color());
/// ```
#[must_use]
pub fn detect_stream_with_choice(stream: Stream, choice: ColorChoice) -> ColorSupport {
    let support = detect_with(&Context::from_stream(stream).choice(choice));
    // Only when color will be written, so that a result without color changes nothing.
    #[cfg(windows)]
    if support.has_color() && !crate::windows::enable_ansi(stream) {
        return refused(support);
    }
    support
}

/// The result for a console that cannot interpret ANSI sequences.
// Compiled for the tests of every system, because a real console rarely refuses.
#[cfg(any(windows, test))]
fn refused(support: ColorSupport) -> ColorSupport {
    match support.source {
        // The user asked for color whatever the output can do.
        Source::Choice | Source::ForceColor | Source::CliColorForce => support,
        _ => ColorSupport {
            level: ColorLevel::None,
            source: Source::UnsupportedConsole,
            ..support
        },
    }
}

/// Detects the color support described by a [`Context`], without reading any process state.
///
/// The rules are described in the [crate documentation](crate#precedence).
///
/// ```
/// use console_colors::{Context, Source, detect_with};
///
/// let context = Context::new().terminal(true).var("NO_COLOR", "1");
/// let support = detect_with(&context);
///
/// assert!(!support.has_color());
/// assert_eq!(support.source(), Source::NoColor);
/// ```
#[must_use]
pub fn detect_with(context: &Context) -> ColorSupport {
    let (level, source) = resolve(context);
    ColorSupport {
        level,
        source,
        terminal: context.terminal,
        ci: is_ci(context),
    }
}

/// Applies the explicit user settings, then falls back to the terminal capability.
fn resolve(context: &Context) -> (ColorLevel, Source) {
    // Before every variable: an option typed for one command is more specific than the environment.
    match context.choice {
        ColorChoice::Never => return (ColorLevel::None, Source::Choice),
        ColorChoice::Always => return (forced_level(context), Source::Choice),
        ColorChoice::Auto => {}
    }

    // First of the variables, so that a user who asked for no color never receives escape codes.
    if context.get("NO_COLOR").is_some() {
        return (ColorLevel::None, Source::NoColor);
    }

    if let Some(value) = context.get("FORCE_COLOR") {
        let level = match value {
            "false" => ColorLevel::None,
            _ => numeric_level(value).unwrap_or_else(|| forced_level(context)),
        };
        return (level, Source::ForceColor);
    }

    // `0` means "do not force", not "disable".
    if context
        .get("CLICOLOR_FORCE")
        .is_some_and(|value| value != "0")
    {
        return (forced_level(context), Source::CliColorForce);
    }

    if context.get("CLICOLOR") == Some("0") {
        return (ColorLevel::None, Source::CliColorDisabled);
    }

    // CI is no exception: `command > file` in a CI job must not write escape codes to the file.
    if !context.terminal {
        return (ColorLevel::None, Source::NotATerminal);
    }

    capability(context)
}

/// The level requested by a numeric `FORCE_COLOR`, or `None` when the value is not a number.
fn numeric_level(value: &str) -> Option<ColorLevel> {
    if !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    // Compared as text, so that a number too large for an integer type still means "3 or more".
    Some(match value.trim_start_matches('0') {
        "" => ColorLevel::None,
        "1" => ColorLevel::Ansi16,
        "2" => ColorLevel::Ansi256,
        _ => ColorLevel::TrueColor,
    })
}

/// The level to use when color is forced without a requested level.
fn forced_level(context: &Context) -> ColorLevel {
    match capability(context).0 {
        // Forcing must produce color even when nothing was detected.
        ColorLevel::None => ColorLevel::Ansi16,
        level => level,
    }
}

/// What the terminal can display, ignoring whether the user wants color.
fn capability(context: &Context) -> (ColorLevel, Source) {
    let term = context.get("TERM");

    // Before the other indicators: they can be inherited from a terminal that is no longer the output.
    if term.is_some_and(|term| is_colorless(term, context.windows)) {
        return (ColorLevel::None, Source::Term);
    }

    if matches!(context.get("COLORTERM"), Some("truecolor" | "24bit")) {
        return (ColorLevel::TrueColor, Source::ColorTerm);
    }

    if term.is_some_and(is_truecolor_term) {
        return (ColorLevel::TrueColor, Source::Term);
    }

    // Before the generic `TERM` suffixes: these applications often announce `xterm-256color`.
    match context.get("TERM_PROGRAM") {
        Some("iTerm.app" | "WezTerm" | "ghostty" | "vscode") => {
            return (ColorLevel::TrueColor, Source::TermProgram);
        }
        Some("Apple_Terminal") => return (ColorLevel::Ansi256, Source::TermProgram),
        _ => {}
    }

    if let Some(term) = term {
        return (term_level(term), Source::Term);
    }

    // Windows 10 consoles display truecolor and do not set `TERM`.
    if context.windows {
        return (ColorLevel::TrueColor, Source::WindowsConsole);
    }

    let hinted = context.get("COLORTERM").is_some()
        || context.get("CLICOLOR").is_some_and(|value| value != "0")
        || is_ci(context);
    if hinted {
        (ColorLevel::Ansi16, Source::Hint)
    } else {
        (ColorLevel::None, Source::Default)
    }
}

/// Terminal types without any color.
fn is_colorless(term: &str, windows: bool) -> bool {
    matches!(term, "dumb" | "unknown")
        || term.ends_with("-mono")
        || (is_dec_terminal(term) && !is_color_dec_terminal(term))
        // On Windows, the Cygwin terminal type does not accept ANSI sequences from native programs.
        || (windows && term == "cygwin")
}

/// DEC video terminals, named `vt` or `dec-vt` followed by the model number.
fn is_dec_terminal(term: &str) -> bool {
    term.strip_prefix("dec-")
        .unwrap_or(term)
        .strip_prefix("vt")
        // The digit keeps out unrelated names such as `vte`.
        .is_some_and(|model| model.starts_with(|first: char| first.is_ascii_digit()))
}

/// The only DEC entries that terminfo gives colors: every other one ignores ANSI color sequences,
/// including the VT340, whose color screen is for graphics only.
fn is_color_dec_terminal(term: &str) -> bool {
    matches!(term, "vt100+" | "vt525" | "vt525-w")
}

/// Terminal types that are known to display 24-bit colors.
fn is_truecolor_term(term: &str) -> bool {
    term.ends_with("-direct")
        || term.ends_with("-truecolor")
        // Variants such as `xterm-direct2` and `xterm-direct256` add a number after the suffix.
        || term.starts_with("xterm-direct")
        // SSH forwards `TERM` but usually not `COLORTERM`, so the name can be the only indicator.
        || matches!(
            term,
            "alacritty"
                | "contour"
                | "foot"
                | "foot-extra"
                | "ghostty"
                | "iterm2"
                | "kitty"
                | "mintty"
                | "rio"
                | "wezterm"
                | "xterm-ghostty"
                | "xterm-kitty"
                | "xterm-rio"
        )
}

/// The level of a terminal type that has color.
fn term_level(term: &str) -> ColorLevel {
    // Anywhere in the name, because GNU Screen adds a suffix, as in `screen-256color-bce`.
    if term.ends_with("256") || term.contains("256color") {
        ColorLevel::Ansi256
    } else if matches!(term, "ansi" | "cygwin" | "linux")
        || term.ends_with("-8color")
        || is_color_dec_terminal(term)
    {
        ColorLevel::Ansi8
    } else {
        // Current terminal emulators with an unlisted name have the bright colors.
        ColorLevel::Ansi16
    }
}

/// Some tools set `CI=false` or `CI=0` to say that they do not run in CI.
fn is_ci(context: &Context) -> bool {
    context
        .get("CI")
        .is_some_and(|value| !matches!(value, "0" | "false"))
}
