//! Gives `console` the colors that `console-colors` detected, then writes a report or JSON.
//!
//! ```text
//! cargo run --example console -- [--color auto|always|never] [--json]
//! ```

use clap::Parser;
use console::Style;
use console_colors::{
    ColorChoice, ColorLevel, ColorSupport, Context, Source, Stream, detect_stream, detect_with,
    set_color_choice,
};

#[derive(Parser)]
struct Cli {
    /// When to use color.
    #[arg(long, value_name = "WHEN", default_value = "auto")]
    color: clap::ColorChoice,

    /// Write the report as JSON.
    #[arg(long)]
    json: bool,
}

fn main() {
    let cli = Cli::parse();
    set_color_choice(match cli.color {
        clap::ColorChoice::Auto => ColorChoice::Auto,
        clap::ColorChoice::Always => ColorChoice::Always,
        clap::ColorChoice::Never => ColorChoice::Never,
    });

    // At the start of the application, so that every crate that uses the default styles follows.
    let stdout = detect_stream(Stream::Stdout);
    let stderr = stderr_support();
    apply_to_console(stdout, stderr);

    if cli.json {
        print_json(stdout);
    } else {
        println!("{}", accent(stdout.level()).apply_to("3 files checked"));
    }
    eprintln!(
        "{}",
        accent(stderr.level())
            .for_stderr()
            .apply_to("warning: 1 file skipped")
    );
}

/// The support of stderr, with color in the logs of GitHub Actions.
fn stderr_support() -> ColorSupport {
    let support = detect_stream(Stream::Stderr);
    // The log viewer displays colors, but the job has no terminal.
    // Only this reason is overridden, so `NO_COLOR` and `--color never` still apply.
    let in_github_actions = std::env::var_os("GITHUB_ACTIONS").is_some_and(|value| value == "true");
    if support.source() == Source::NotATerminal && in_github_actions {
        return detect_with(&Context::from_env().terminal(true));
    }
    support
}

/// Replaces the detection of `console`, which reads fewer variables.
fn apply_to_console(stdout: ColorSupport, stderr: ColorSupport) {
    console::set_colors_enabled(stdout.has_color());
    console::set_colors_enabled_stderr(stderr.has_color());
    // For the crates that ask `console` before they choose a color.
    // `console` writes an RGB style whatever this says, so `accent` also checks the level.
    console::set_true_colors_enabled(stdout.level() == ColorLevel::TrueColor);
    console::set_true_colors_enabled_stderr(stderr.level() == ColorLevel::TrueColor);
}

/// A color that the output can display.
fn accent(level: ColorLevel) -> Style {
    match level {
        ColorLevel::TrueColor => Style::new().true_color(255, 135, 0),
        ColorLevel::Ansi256 => Style::new().color256(208),
        // Without `bright`, for which `console` writes a 256-color sequence.
        ColorLevel::None | ColorLevel::Ansi8 | ColorLevel::Ansi16 => Style::new().yellow(),
    }
}

/// Writes JSON with color on a terminal only, so that `--color always | jq` stays readable by `jq`.
fn print_json(stdout: ColorSupport) {
    let value = "3";
    if stdout.is_terminal() && stdout.has_color() {
        println!(
            "{{\"checked\": {}}}",
            accent(stdout.level()).apply_to(value)
        );
    } else {
        println!("{{\"checked\": {value}}}");
    }
}
