//! Colors the help and the argument errors of `clap` like the rest of the application.
//!
//! `clap` has one color setting for stdout and stderr, and prints while it parses.
//! So the application parses first, and chooses the color only when `clap` has something to print.
//!
//! ```text
//! cargo run --example clap -- [--color auto|always|never] --help
//! ```

use std::ffi::{OsStr, OsString};

use clap::{CommandFactory, Parser};
use console_colors::{ColorChoice, Stream, detect_stream, set_color_choice};

#[derive(Parser)]
struct Cli {
    /// When to use color.
    #[arg(long, value_name = "WHEN", default_value = "auto", global = true)]
    color: clap::ColorChoice,
}

fn main() {
    let cli = parse();
    set_color_choice(match cli.color {
        clap::ColorChoice::Auto => ColorChoice::Auto,
        clap::ColorChoice::Always => ColorChoice::Always,
        clap::ColorChoice::Never => ColorChoice::Never,
    });
    println!("{:?}", detect_stream(Stream::Stdout));
}

/// Parses the arguments, and prints help or an error with the color of the stream it goes to.
fn parse() -> Cli {
    Cli::try_parse().unwrap_or_else(|error| {
        // There is no parsed `Cli`, so the option is read from the arguments.
        set_color_choice(color_option(std::env::args_os().skip(1)));
        // Help goes to stdout and errors go to stderr.
        let stream = if error.use_stderr() {
            Stream::Stderr
        } else {
            Stream::Stdout
        };
        let color = if detect_stream(stream).has_color() {
            clap::ColorChoice::Always
        } else {
            clap::ColorChoice::Never
        };
        // Parsed again, because an error keeps the color setting of its command.
        match Cli::command().color(color).try_get_matches() {
            Err(colored) => colored.exit(),
            // The same arguments fail again, but the types do not say so.
            Ok(_) => error.exit(),
        }
    })
}

/// The value of `--color`, read from arguments that `clap` did not accept.
fn color_option(args: impl Iterator<Item = OsString>) -> ColorChoice {
    // After `--`, `--color` is a value and not an option.
    let mut args = args.take_while(|arg| arg != "--");
    while let Some(arg) = args.next() {
        let value = match arg.to_str() {
            Some("--color") => args.next(),
            Some(arg) => arg.strip_prefix("--color=").map(OsString::from),
            None => None,
        };
        match value.as_deref().and_then(OsStr::to_str) {
            Some("always") => return ColorChoice::Always,
            Some("never") => return ColorChoice::Never,
            _ => {}
        }
    }
    ColorChoice::Auto
}
