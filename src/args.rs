//! The `--color` and `--no-color` options for applications that use `clap`,
//! and the conversions between both `ColorChoice` types.

use std::cmp::Ordering;
use std::ffi::OsString;
use std::io::Write;

use clap::error::ErrorKind;
use clap::parser::ValueSource;
use clap::{Arg, ArgAction, ArgMatches, Args, Command, Error, FromArgMatches, Parser};

use crate::{ColorChoice, Stream, detect_stream, set_color_choice};

#[cfg(test)]
mod tests;

const COLOR: &str = "color";
const NO_COLOR: &str = "no_color";

/// The `--color` and `--no-color` options of a `clap` command.
///
/// Requires the `clap` feature of this crate, and version 4 of `clap`.
///
/// | Option | Choice |
/// | --- | --- |
/// | None | [`ColorChoice::Auto`] |
/// | `--color` | [`ColorChoice::Always`] |
/// | `--no-color` | [`ColorChoice::Never`] |
///
/// Giving both is an argument error.
/// Both options are global, so a user can write them before or after a subcommand.
///
/// An application parses its arguments with [`parse`], which records the choice:
///
/// ```rust,no_run
/// #[derive(clap::Parser)]
/// struct Cli {
///     #[command(flatten)]
///     color: console_colors::ColorArgs,
/// }
///
/// let cli: Cli = console_colors::parse();
/// ```
///
/// The parsing functions of `clap` do not record the choice.
/// An application that uses them gives [`choice`](Self::choice) to [`set_color_choice`],
/// and can use [`exit_with_clap_error`] for the help and the errors.
///
/// # Another default
///
/// An application changes the default of an option with `clap`. An option that the user gives still wins:
///
/// ```
/// use clap::{CommandFactory, FromArgMatches, Parser};
/// use console_colors::{ColorArgs, ColorChoice};
///
/// #[derive(Parser)]
/// struct Cli {
///     #[command(flatten)]
///     color: ColorArgs,
/// }
///
/// let command = Cli::command().mut_arg("color", |arg| arg.default_value("true"));
///
/// let matches = command.clone().get_matches_from(["app"]);
/// assert_eq!(Cli::from_arg_matches(&matches)?.color.choice(), ColorChoice::Always);
///
/// let matches = command.get_matches_from(["app", "--no-color"]);
/// assert_eq!(Cli::from_arg_matches(&matches)?.color.choice(), ColorChoice::Never);
/// # Ok::<(), clap::Error>(())
/// ```
///
/// `clap` returns no value with the help or an error, so these do not follow this default.
/// For a default that they follow, such as one from a configuration file,
/// call [`set_color_choice`] before [`parse`], which keeps that choice when the user gives no option.
///
/// # Without the derive API
///
/// Add the options with [`Args::augment_args`]
/// and read them with [`FromArgMatches::from_arg_matches`].
/// The arguments have the identifiers `color` and `no_color`,
/// which no other argument of the command can use.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ColorArgs {
    choice: ColorChoice,
}

impl ColorArgs {
    /// The choice of the user.
    #[must_use]
    pub fn choice(&self) -> ColorChoice {
        self.choice
    }
}

// Written by hand, because the derive macros would add `syn` to the dependencies of every user of the feature.
impl Args for ColorArgs {
    fn augment_args(command: Command) -> Command {
        command
            .arg(
                Arg::new(COLOR)
                    .long("color")
                    .help("Always use color")
                    .action(ArgAction::SetTrue)
                    .global(true)
                    .conflicts_with(NO_COLOR),
            )
            .arg(
                Arg::new(NO_COLOR)
                    .long("no-color")
                    .help("Never use color")
                    .action(ArgAction::SetTrue)
                    .global(true),
            )
    }

    fn augment_args_for_update(command: Command) -> Command {
        Self::augment_args(command)
    }
}

impl FromArgMatches for ColorArgs {
    fn from_arg_matches(matches: &ArgMatches) -> Result<Self, Error> {
        let (color, no_color) = (enabled_by(matches, COLOR), enabled_by(matches, NO_COLOR));
        // `clap` checks conflicts for each command before it shares the global options,
        // so it accepts one option before a subcommand and the other after it.
        // With different sources there is no conflict: an option of the user replaces a default.
        if color.is_some() && color == no_color {
            return Err(Error::raw(
                ErrorKind::ArgumentConflict,
                "the argument '--color' cannot be used with '--no-color'",
            ));
        }
        Ok(Self {
            choice: choice_of(color, no_color),
        })
    }

    fn update_from_arg_matches(&mut self, matches: &ArgMatches) -> Result<(), Error> {
        let updated = Self::from_arg_matches(matches)?;
        // An update without either option keeps the previous choice, which a default must not replace.
        let source = enabled_by(matches, COLOR).max(enabled_by(matches, NO_COLOR));
        if source > Some(ValueSource::DefaultValue) {
            *self = updated;
        }
        Ok(())
    }
}

/// Parses the arguments of the process, and records the choice of the user.
///
/// Requires the `clap` feature of this crate.
///
/// It replaces [`Parser::parse`] in an application with [`ColorArgs`]:
///
/// - `--color` or `--no-color` is recorded with [`set_color_choice`].
///   Without either, the [default set with `clap`](ColorArgs#another-default) is recorded.
///   Without a default, a choice recorded before, such as one from a configuration file, does not change.
/// - Help and argument errors are printed with [`exit_with_clap_error`], so they follow the same choice.
///
/// Only an application should call it, never a library, because it records the choice of the process.
///
/// ```rust,no_run
/// #[derive(clap::Parser)]
/// struct Cli {
///     #[command(flatten)]
///     color: console_colors::ColorArgs,
/// }
///
/// let cli: Cli = console_colors::parse();
/// ```
///
/// To change the command or how it is parsed, use `clap` directly with [`exit_with_clap_error`].
#[must_use]
pub fn parse<C: Parser>() -> C {
    let (cli, choice) =
        try_parse_from(std::env::args_os()).unwrap_or_else(|error| exit_with_clap_error(error));
    record(choice);
    cli
}

/// Prints the help, the version or the error that `clap` returned, then exits the process.
///
/// Requires the `clap` feature of this crate.
///
/// It replaces [`Error::exit`] in an application with [`ColorArgs`], and uses the same streams and exit codes.
/// The colors follow [`detect_stream`] for the stream of the message,
/// and the `--color` or `--no-color` in the arguments of the process.
/// The styles of the command still apply, but not its [`Command::color`] setting.
///
/// `clap` returns an error for every way to parse, so the application keeps control of the command:
///
/// ```rust,no_run
/// use clap::Parser;
/// use console_colors::{ColorArgs, exit_with_clap_error, set_color_choice};
///
/// #[derive(Parser)]
/// struct Cli {
///     #[command(flatten)]
///     color: ColorArgs,
/// }
///
/// let cli = Cli::try_parse().unwrap_or_else(|error| exit_with_clap_error(error));
/// set_color_choice(cli.color.choice());
/// ```
///
/// The [`clap_advanced` example](https://github.com/noirbizarre/console-colors/blob/main/examples/clap_advanced.rs)
/// changes the command, and reports an error of the application in the same way.
///
/// An application with another `--color` option, such as one that takes a value, should not call it:
/// `--color never` would be read as `--color`.
pub fn exit_with_clap_error(error: Error) -> ! {
    // There are no parsed options, so they are read from the arguments.
    record(choice_in(std::env::args_os().skip(1)));
    // Help and version go to stdout, and errors go to stderr.
    let stream = if error.use_stderr() {
        Stream::Stderr
    } else {
        Stream::Stdout
    };
    let text = message(&error, detect_stream(stream).has_color());
    // Like `clap`, ignores a failure to write: the reader of a pipe can be closed already.
    let _ = match stream {
        Stream::Stdout => {
            let mut output = std::io::stdout().lock();
            output
                .write_all(text.as_bytes())
                .and_then(|()| output.flush())
        }
        Stream::Stderr => std::io::stderr().write_all(text.as_bytes()),
    };
    std::process::exit(error.exit_code())
}

/// Records the choice of the arguments, which replaces a choice recorded before.
fn record(choice: ColorChoice) {
    // Without an option, the choice of a configuration file still applies.
    if choice != ColorChoice::Auto {
        set_color_choice(choice);
    }
}

/// Parses like [`Parser::try_parse_from`], and also returns the choice of the user.
fn try_parse_from<C: Parser>(
    args: impl IntoIterator<Item = OsString>,
) -> Result<(C, ColorChoice), Error> {
    let mut matches = C::command().try_get_matches_from(args)?;
    // Before the conversion, which removes the values from the matches.
    let choice = choice_of(enabled_by(&matches, COLOR), enabled_by(&matches, NO_COLOR));
    let cli =
        C::from_arg_matches_mut(&mut matches).map_err(|error| error.format(&mut C::command()))?;
    Ok((cli, choice))
}

/// What enabled the flag in the command or one of its subcommands, or `None` when it is not enabled.
fn enabled_by(matches: &ArgMatches, id: &str) -> Option<ValueSource> {
    // The application may not have `ColorArgs`, or may have another argument with this name.
    let source = match matches.try_get_one::<bool>(id) {
        Ok(Some(true)) => matches.value_source(id),
        _ => None,
    };
    let nested = matches
        .subcommand()
        .and_then(|(_, matches)| enabled_by(matches, id));
    source.max(nested)
}

/// The choice in arguments that `clap` did not accept.
fn choice_in(args: impl IntoIterator<Item = OsString>) -> ColorChoice {
    let (mut color, mut no_color) = (false, false);
    // After `--`, `--color` is a value and not an option.
    for arg in args.into_iter().take_while(|arg| arg != "--") {
        color |= arg == "--color";
        no_color |= arg == "--no-color";
    }
    choice_of(color, no_color)
}

/// The choice for two flags: the greater one wins, so an option of the user wins over a default.
///
/// Two equal flags choose nothing: neither is enabled, or both are, which is an error reported elsewhere.
fn choice_of<T: Ord>(color: T, no_color: T) -> ColorChoice {
    match color.cmp(&no_color) {
        Ordering::Greater => ColorChoice::Always,
        Ordering::Less => ColorChoice::Never,
        Ordering::Equal => ColorChoice::Auto,
    }
}

/// The text of the error, with or without escape sequences.
fn message(error: &Error, color: bool) -> String {
    let text = error.render();
    if color {
        text.ansi().to_string()
    } else {
        text.to_string()
    }
}

/// Requires the `clap` feature.
///
/// For an application that declares its own option with the choice of `clap`:
///
/// ```
/// use console_colors::{ColorChoice, set_color_choice};
///
/// let option = clap::ColorChoice::Never;
/// set_color_choice(option.into());
/// # assert_eq!(ColorChoice::from(option), ColorChoice::Never);
/// ```
impl From<clap::ColorChoice> for ColorChoice {
    fn from(choice: clap::ColorChoice) -> Self {
        match choice {
            clap::ColorChoice::Auto => Self::Auto,
            clap::ColorChoice::Always => Self::Always,
            clap::ColorChoice::Never => Self::Never,
        }
    }
}

/// Requires the `clap` feature.
///
/// With [`ColorChoice::Auto`], `clap` detects the colors itself and does not follow the rules of this crate.
impl From<ColorChoice> for clap::ColorChoice {
    fn from(choice: ColorChoice) -> Self {
        match choice {
            ColorChoice::Auto => Self::Auto,
            ColorChoice::Always => Self::Always,
            ColorChoice::Never => Self::Never,
        }
    }
}
