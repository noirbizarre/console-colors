//! The `--color` and `--no-color` options of the `clap` feature.

use clap::error::ErrorKind;
use clap::{Args, Command, CommandFactory, FromArgMatches, Parser, Subcommand};
use console_colors::{ColorArgs, ColorChoice};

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

/// The choice that the arguments select, or the kind of the error.
fn parse(args: &[&str]) -> Result<ColorChoice, ErrorKind> {
    Cli::try_parse_from([&["app"], args].concat())
        .map(|cli| cli.color.choice())
        .map_err(|error| error.kind())
}

#[test]
fn no_option_selects_auto() {
    assert_eq!(parse(&[]), Ok(ColorChoice::Auto));
    assert_eq!(parse(&["check"]), Ok(ColorChoice::Auto));
}

#[test]
fn each_option_selects_its_choice_before_and_after_a_subcommand() {
    for (option, choice) in [
        ("--color", ColorChoice::Always),
        ("--no-color", ColorChoice::Never),
    ] {
        assert_eq!(parse(&[option]), Ok(choice));
        assert_eq!(parse(&[option, "check"]), Ok(choice));
        assert_eq!(parse(&["check", option]), Ok(choice));
    }
}

#[test]
fn both_options_are_rejected_wherever_they_are() {
    for args in [
        ["--color", "--no-color"].as_slice(),
        &["--no-color", "--color"],
        &["check", "--color", "--no-color"],
        // `clap` does not find these conflicts itself.
        &["--color", "check", "--no-color"],
        &["--no-color", "check", "--color"],
    ] {
        assert_eq!(parse(args), Err(ErrorKind::ArgumentConflict), "{args:?}");
        let message = Cli::try_parse_from([&["app"], args].concat())
            .unwrap_err()
            .to_string();
        assert!(message.contains("'--color'"), "{message}");
        assert!(message.contains("'--no-color'"), "{message}");
    }
}

#[test]
fn a_value_is_rejected() {
    assert!(parse(&["--color=always"]).is_err());
    assert!(parse(&["--color", "always"]).is_err());
}

#[test]
fn an_update_without_an_option_keeps_the_choice() {
    // Without a subcommand, because `clap` requires one in every update of a command that has any.
    #[derive(Parser)]
    struct Cli {
        #[command(flatten)]
        color: ColorArgs,
    }

    let mut cli = Cli::try_parse_from(["app", "--no-color"]).unwrap();
    cli.try_update_from(["app"]).unwrap();
    assert_eq!(cli.color.choice(), ColorChoice::Never);
    cli.try_update_from(["app", "--color"]).unwrap();
    assert_eq!(cli.color.choice(), ColorChoice::Always);
}

/// The choice that the arguments select when one option is enabled by default.
fn parse_with_default(option: &str, args: &[&str]) -> Result<ColorChoice, ErrorKind> {
    Cli::command()
        .mut_arg(option, |arg| arg.default_value("true"))
        .try_get_matches_from([&["app"], args].concat())
        .and_then(|matches| Cli::from_arg_matches(&matches))
        .map(|cli| cli.color.choice())
        .map_err(|error| error.kind())
}

#[test]
fn an_option_wins_over_a_default_set_with_clap() {
    for (default, choice) in [
        ("color", ColorChoice::Always),
        ("no_color", ColorChoice::Never),
    ] {
        assert_eq!(parse_with_default(default, &[]), Ok(choice));
        assert_eq!(parse_with_default(default, &["check"]), Ok(choice));
        for (option, choice) in [
            ("--color", ColorChoice::Always),
            ("--no-color", ColorChoice::Never),
        ] {
            assert_eq!(parse_with_default(default, &[option]), Ok(choice));
            assert_eq!(parse_with_default(default, &["check", option]), Ok(choice));
            assert_eq!(parse_with_default(default, &[option, "check"]), Ok(choice));
        }
    }
}

#[test]
fn both_options_are_rejected_with_a_default() {
    for args in [
        ["--color", "--no-color"].as_slice(),
        &["--color", "check", "--no-color"],
    ] {
        assert_eq!(
            parse_with_default("color", args),
            Err(ErrorKind::ArgumentConflict)
        );
    }
}

#[test]
fn a_default_does_not_replace_the_choice_in_an_update() {
    let command = ColorArgs::augment_args(Command::new("app"))
        .mut_arg("color", |arg| arg.default_value("true"));
    let mut args = ColorArgs::default();
    let matches = command.clone().get_matches_from(["app", "--no-color"]);
    args.update_from_arg_matches(&matches).unwrap();
    args.update_from_arg_matches(&command.get_matches_from(["app"]))
        .unwrap();
    assert_eq!(args.choice(), ColorChoice::Never);
}

#[test]
fn the_options_work_without_the_derive_api() {
    let matches = ColorArgs::augment_args(Command::new("app"))
        .try_get_matches_from(["app", "--no-color"])
        .unwrap();
    let args = ColorArgs::from_arg_matches(&matches).unwrap();
    assert_eq!(args.choice(), ColorChoice::Never);
}

#[test]
fn a_choice_keeps_its_meaning_when_converted_from_and_to_clap() {
    for (choice, clap_choice) in [
        (ColorChoice::Auto, clap::ColorChoice::Auto),
        (ColorChoice::Always, clap::ColorChoice::Always),
        (ColorChoice::Never, clap::ColorChoice::Never),
    ] {
        assert_eq!(ColorChoice::from(clap_choice), choice);
        assert_eq!(clap::ColorChoice::from(choice), clap_choice);
    }
}
