use clap::error::ErrorKind;
use clap::{Parser, Subcommand};

use super::*;

#[derive(Debug, Parser)]
struct Cli {
    #[command(flatten)]
    color: ColorArgs,

    #[command(subcommand)]
    command: Option<Sub>,
}

#[derive(Debug, Subcommand)]
enum Sub {
    Check,
}

fn os(args: &[&str]) -> Vec<OsString> {
    args.iter().map(OsString::from).collect()
}

fn parsed<C: Parser>(args: &[&str]) -> Result<(C, ColorChoice), Error> {
    try_parse_from(os(&[&["app"], args].concat()))
}

#[test]
fn parsing_returns_the_choice_to_record() {
    for (args, expected) in [
        ([].as_slice(), ColorChoice::Auto),
        (&["--color"], ColorChoice::Always),
        (&["check", "--no-color"], ColorChoice::Never),
    ] {
        let (cli, choice) = parsed::<Cli>(args).unwrap();
        assert_eq!(choice, expected);
        assert_eq!(cli.color.choice(), expected);
    }
}

#[test]
fn options_declared_by_a_subcommand_only_are_found() {
    #[derive(Debug, Parser)]
    struct Nested {
        #[command(subcommand)]
        _command: NestedSub,
    }

    #[derive(Debug, Subcommand)]
    enum NestedSub {
        Check {
            #[command(flatten)]
            _color: ColorArgs,
        },
    }

    let (_, choice) = parsed::<Nested>(&["check", "--no-color"]).unwrap();
    assert_eq!(choice, ColorChoice::Never);
}

#[test]
fn an_application_with_its_own_color_option_can_be_parsed() {
    #[derive(Debug, Parser)]
    struct Own {
        #[arg(long)]
        color: String,
    }

    let (cli, choice) = parsed::<Own>(&["--color", "never"]).unwrap();
    assert_eq!(cli.color, "never");
    // Only `ColorArgs` is understood: the application converts its own option.
    assert_eq!(choice, ColorChoice::Auto);
}

#[test]
fn a_conflict_around_a_subcommand_shows_the_usage() {
    let error = parsed::<Cli>(&["--color", "check", "--no-color"]).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::ArgumentConflict);
    let text = message(&error, false);
    assert!(text.contains("'--no-color'\n\nUsage:"), "{text}");
    assert!(text.ends_with('\n'), "{text}");
}

#[test]
fn the_choice_is_found_in_arguments_that_clap_rejected() {
    for (args, expected) in [
        ([].as_slice(), ColorChoice::Auto),
        (&["--color", "--wrong"], ColorChoice::Always),
        (&["--wrong", "--no-color"], ColorChoice::Never),
        (&["--color", "--no-color"], ColorChoice::Auto),
        // After `--`, an argument is a value and not an option.
        (&["--", "--color"], ColorChoice::Auto),
    ] {
        assert_eq!(choice_in(os(args)), expected, "{args:?}");
    }
}

#[test]
fn a_message_has_escape_sequences_only_with_color() {
    for args in [["--help"], ["--wrong"]] {
        let error = parsed::<Cli>(&args).unwrap_err();
        assert!(message(&error, true).contains('\u{1b}'));
        let plain = message(&error, false);
        assert!(!plain.contains('\u{1b}'));
        assert!(plain.contains("Usage:"));
    }
}
