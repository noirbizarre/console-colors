//! The inputs of a detection.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::IsTerminal;

use crate::ColorChoice;
use crate::choice::recorded;

/// Every variable the detection reads.
///
/// [`Context::from_env`] copies these and nothing else, so that a context never holds unrelated secrets.
const VARIABLES: [&str; 8] = [
    "CI",
    "CLICOLOR",
    "CLICOLOR_FORCE",
    "COLORTERM",
    "FORCE_COLOR",
    "NO_COLOR",
    "TERM",
    "TERM_PROGRAM",
];

/// A standard output stream of the current process.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stream {
    /// Standard output.
    Stdout,
    /// Standard error.
    Stderr,
}

impl Stream {
    fn is_terminal(self) -> bool {
        match self {
            Self::Stdout => std::io::stdout().is_terminal(),
            Self::Stderr => std::io::stderr().is_terminal(),
        }
    }
}

/// The environment and terminal that a detection runs against.
///
/// Use it with [`detect_with`](crate::detect_with) to test how an application behaves,
/// or to detect the support of an output other than stdout and stderr.
///
/// ```
/// use console_colors::{ColorLevel, Context, detect_with};
///
/// let context = Context::new().terminal(true).var("TERM", "xterm-256color");
///
/// assert_eq!(detect_with(&context).level(), ColorLevel::Ansi256);
/// ```
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Context {
    variables: BTreeMap<String, OsString>,
    pub(crate) terminal: bool,
    pub(crate) windows: bool,
    pub(crate) choice: ColorChoice,
}

impl Context {
    /// An empty context: no variable, not a terminal, not Windows and [`ColorChoice::Auto`].
    ///
    /// Nothing is read from the process, so the same calls give the same result on every machine.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The environment variables, operating system and recorded [`ColorChoice`] of the current process.
    ///
    /// The output is not a terminal until [`terminal`](Self::terminal) says otherwise,
    /// because only the caller knows which output it writes to.
    ///
    /// ```
    /// use std::io::IsTerminal;
    ///
    /// use console_colors::{Context, detect_with};
    ///
    /// let tty = std::io::stdin().is_terminal();
    /// let support = detect_with(&Context::from_env().terminal(tty));
    /// assert_eq!(support.is_terminal(), tty);
    /// ```
    #[must_use]
    pub fn from_env() -> Self {
        // With the choice, so that detecting another output does not lose the option of the user.
        let context = Self::new().windows(cfg!(windows)).choice(recorded());
        VARIABLES.into_iter().fold(context, |context, name| {
            // `var_os` keeps a value that is not valid UTF-8, which `var` would report as an error.
            match std::env::var_os(name) {
                Some(value) => context.var(name, value),
                None => context,
            }
        })
    }

    /// The context of one standard stream of the current process.
    pub(crate) fn from_stream(stream: Stream) -> Self {
        Self::from_env().terminal(stream.is_terminal())
    }

    /// Sets an environment variable, replacing any previous value.
    ///
    /// Names are case-sensitive.
    #[must_use]
    pub fn var(mut self, name: impl Into<String>, value: impl Into<OsString>) -> Self {
        self.variables.insert(name.into(), value.into());
        self
    }

    /// Sets whether the output is a terminal.
    #[must_use]
    pub fn terminal(mut self, terminal: bool) -> Self {
        self.terminal = terminal;
        self
    }

    /// Sets whether the program runs on Windows, where `TERM` is usually unset.
    #[must_use]
    pub fn windows(mut self, windows: bool) -> Self {
        self.windows = windows;
        self
    }

    /// Sets the choice of the user, without changing the choice of the process.
    #[must_use]
    pub fn choice(mut self, choice: ColorChoice) -> Self {
        self.choice = choice;
        self
    }

    /// The value of a variable, or `None` when it is unset or empty.
    pub(crate) fn get(&self, name: &str) -> Option<&str> {
        let value = self.variables.get(name).filter(|value| !value.is_empty())?;
        // A value that is not valid UTF-8 is still set: `NO_COLOR` must honor it.
        // The replacement character matches no known value.
        Some(value.to_str().unwrap_or("\u{FFFD}"))
    }
}
