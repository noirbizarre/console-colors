//! Adds `--color` and `--no-color`, and colors the help and the argument errors like the rest of the application.
//!
//! ```text
//! cargo run --example clap -- [--color|--no-color] --help
//! ```

use clap::Parser;
use console_colors::{ColorArgs, Stream, detect_stream};

#[derive(Parser)]
struct Cli {
    #[command(flatten)]
    color: ColorArgs,
}

fn main() {
    // Records the choice, so every later detection follows it.
    let cli: Cli = console_colors::parse();
    println!("{:?}", cli.color.choice());
    println!("{:?}", detect_stream(Stream::Stdout));
}
