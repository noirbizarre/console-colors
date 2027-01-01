//! The `--color` and `--no-color` options for applications that use `clap`,
//! and the conversions between both `ColorChoice` types.

use clap::error::ErrorKind;
use clap::{Arg, ArgAction, ArgMatches, Args, Command, Error, FromArgMatches};

use crate::ColorChoice;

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
/// Parsing does not record the choice. The application gives it to
/// [`set_color_choice`](crate::set_color_choice):
///
/// ```rust,no_run
/// use clap::Parser;
/// use console_colors::{ColorArgs, set_color_choice};
///
/// #[derive(Parser)]
/// struct Cli {
///     #[command(flatten)]
///     color: ColorArgs,
/// }
///
/// let cli = Cli::parse();
/// set_color_choice(cli.color.choice());
/// ```
///
/// Without the derive API, add the options with [`Args::augment_args`]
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
        let choice = match (matches.get_flag(COLOR), matches.get_flag(NO_COLOR)) {
            // `clap` checks conflicts for each command before it shares the global options,
            // so it accepts one option before a subcommand and the other after it.
            (true, true) => {
                return Err(Error::raw(
                    ErrorKind::ArgumentConflict,
                    "the argument '--color' cannot be used with '--no-color'\n",
                ));
            }
            (true, false) => ColorChoice::Always,
            (false, true) => ColorChoice::Never,
            (false, false) => ColorChoice::Auto,
        };
        Ok(Self { choice })
    }

    fn update_from_arg_matches(&mut self, matches: &ArgMatches) -> Result<(), Error> {
        let updated = Self::from_arg_matches(matches)?;
        // An update without either option keeps the previous choice.
        if updated.choice != ColorChoice::Auto {
            *self = updated;
        }
        Ok(())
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
