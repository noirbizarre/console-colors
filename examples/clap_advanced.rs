//! Customizes the command and its parsing, and keeps the colors of `console_colors::parse`.
//!
//! The `clap` example is enough for an application that does not change its command.
//!
//! ```text
//! cargo run --example clap_advanced -- [--color|--no-color] check [--jobs N]
//! ```

use clap::builder::styling::{AnsiColor, Styles};
use clap::error::ErrorKind;
use clap::{CommandFactory, FromArgMatches, Parser, Subcommand};
use console_colors::{
    ColorArgs, ColorChoice, Stream, detect_stream, exit_with_clap_error, set_color_choice,
};

#[derive(Parser)]
struct Cli {
    #[command(flatten)]
    color: ColorArgs,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Check the files.
    Check {
        /// The number of files to check at the same time.
        #[arg(long, default_value_t = 1)]
        jobs: usize,
    },
}

fn main() {
    // Before parsing, so that help and errors follow the configuration too.
    set_color_choice(configured_choice());

    let cli = parse().unwrap_or_else(|error| exit_with_clap_error(error));
    // Only when the user gives an option, so that the configuration still applies without one.
    if cli.color.choice() != ColorChoice::Auto {
        set_color_choice(cli.color.choice());
    }

    let Command::Check { jobs } = cli.command;
    println!("jobs: {jobs}");
    println!("{:?}", detect_stream(Stream::Stdout));
}

/// The choice of a configuration file, which a real application would read here.
fn configured_choice() -> ColorChoice {
    ColorChoice::Auto
}

/// Any way to parse works, because `clap` returns the help and the errors instead of printing them.
fn parse() -> Result<Cli, clap::Error> {
    let mut command = Cli::command()
        .version("1.2.3")
        .styles(Styles::styled().header(AnsiColor::Green.on_default().bold()));
    let matches = command.try_get_matches_from_mut(std::env::args_os())?;
    // `format` adds the usage to an error found after `clap` checked the arguments.
    let cli = Cli::from_arg_matches(&matches).map_err(|error| error.format(&mut command))?;

    // A check of the application, reported like the errors of `clap`.
    let Command::Check { jobs } = cli.command;
    if jobs == 0 {
        return Err(command.error(ErrorKind::ValueValidation, "--jobs must be at least 1"));
    }
    Ok(cli)
}
