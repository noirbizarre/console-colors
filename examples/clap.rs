//! Colors the help and the argument errors of `clap` like the rest of the application.
//!
//! `clap` has one color setting for stdout and stderr, and prints while it parses.
//! So the application parses first, and chooses the color only when `clap` has something to print.
//!
//! ```text
//! cargo run --example clap -- [--color|--no-color] --help
//! ```

use std::ffi::OsString;

use clap::{CommandFactory, Parser};
use console_colors::{ColorArgs, ColorChoice, Stream, detect_stream, set_color_choice};

#[derive(Parser)]
struct Cli {
    #[command(flatten)]
    color: ColorArgs,
}

fn main() {
    let cli = parse();
    set_color_choice(cli.color.choice());
    println!("{:?}", detect_stream(Stream::Stdout));
}

/// Parses the arguments, and prints help or an error with the color of the stream it goes to.
fn parse() -> Cli {
    Cli::try_parse().unwrap_or_else(|error| {
        // There is no parsed `Cli`, so the options are read from the arguments.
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
            // Only for an error found after `clap` parsed the arguments, such as `--color` before
            // a subcommand and `--no-color` after it. `clap` then chooses the color itself.
            Ok(_) => error.exit(),
        }
    })
}

/// The choice in arguments that `clap` did not accept.
fn color_option(args: impl Iterator<Item = OsString>) -> ColorChoice {
    let (mut color, mut no_color) = (false, false);
    // After `--`, `--color` is a value and not an option.
    for arg in args.take_while(|arg| arg != "--") {
        color |= arg == "--color";
        no_color |= arg == "--no-color";
    }
    match (color, no_color) {
        (true, false) => ColorChoice::Always,
        (false, true) => ColorChoice::Never,
        // With both, the user made no usable choice.
        _ => ColorChoice::Auto,
    }
}
