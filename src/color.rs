//! The result of a detection.

/// The number of colors an output can display.
///
/// Levels are ordered, so a capability check is a comparison:
///
/// ```
/// use console_colors::ColorLevel;
///
/// assert!(ColorLevel::TrueColor >= ColorLevel::Ansi256);
/// assert!(ColorLevel::Ansi8 < ColorLevel::Ansi16);
/// ```
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ColorLevel {
    // The declaration order is the capability order that `Ord` is derived from.
    /// No color: write plain text.
    #[default]
    None,
    /// The 8 basic ANSI colors.
    Ansi8,
    /// The 8 basic ANSI colors and their bright variants.
    Ansi16,
    /// The 256-color palette.
    Ansi256,
    /// 24-bit RGB colors.
    TrueColor,
}

/// The rule that decided a [`ColorLevel`].
///
/// An application can use it to explain why its output has no color.
/// The precedence of the rules is described in the [crate documentation](crate#precedence).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
// A new indicator adds a variant, which must not break callers.
#[non_exhaustive]
pub enum Source {
    /// The [`ColorChoice`](crate::ColorChoice) of the user disabled or forced color.
    Choice,
    /// `NO_COLOR` disabled color.
    NoColor,
    /// `FORCE_COLOR` disabled color, chose the level or forced color on.
    ForceColor,
    /// `CLICOLOR_FORCE` forced color on.
    CliColorForce,
    /// `CLICOLOR=0` disabled color.
    CliColorDisabled,
    /// The output is not a terminal.
    NotATerminal,
    /// `COLORTERM` announced truecolor.
    ColorTerm,
    /// `TERM` identified the terminal type.
    Term,
    /// `TERM_PROGRAM` identified the terminal application.
    TermProgram,
    /// The output is a Windows console without a `TERM` variable.
    WindowsConsole,
    /// `TERM` is unset, and `COLORTERM`, `CLICOLOR` or `CI` indicated color support.
    Hint,
    /// No variable indicated color support.
    Default,
    /// The Windows console of the stream cannot interpret ANSI sequences.
    UnsupportedConsole,
}

/// The color support resolved for one output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ColorSupport {
    pub(crate) level: ColorLevel,
    pub(crate) source: Source,
    pub(crate) terminal: bool,
    pub(crate) ci: bool,
}

impl ColorSupport {
    /// The number of colors to use.
    #[must_use]
    pub fn level(&self) -> ColorLevel {
        self.level
    }

    /// The rule that decided the level.
    #[must_use]
    pub fn source(&self) -> Source {
        self.source
    }

    /// Whether to write any color at all.
    #[must_use]
    pub fn has_color(&self) -> bool {
        self.level > ColorLevel::None
    }

    /// Whether the output is a terminal.
    #[must_use]
    pub fn is_terminal(&self) -> bool {
        self.terminal
    }

    /// Whether `CI` is set to a value other than `0` or `false`.
    #[must_use]
    pub fn is_ci(&self) -> bool {
        self.ci
    }
}
