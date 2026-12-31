//! Every case builds its own [`Context`], so no result depends on the machine that runs it.

use std::ffi::OsString;

use super::*;
use crate::ColorLevel::{Ansi8, Ansi16, Ansi256, TrueColor};

/// No color, named to avoid shadowing `Option::None`.
const OFF: ColorLevel = ColorLevel::None;

fn context(terminal: bool, variables: &[(&str, &str)]) -> Context {
    variables.iter().fold(
        Context::new().terminal(terminal),
        |context, (name, value)| context.var(*name, *value),
    )
}

#[track_caller]
fn check(context: &Context, level: ColorLevel, source: Source) {
    let support = detect_with(context);
    assert_eq!(
        (support.level(), support.source()),
        (level, source),
        "{context:?}"
    );
}

/// Checks a terminal output.
#[track_caller]
fn tty(variables: &[(&str, &str)], level: ColorLevel, source: Source) {
    check(&context(true, variables), level, source);
}

/// Checks a redirected output.
#[track_caller]
fn piped(variables: &[(&str, &str)], level: ColorLevel, source: Source) {
    check(&context(false, variables), level, source);
}

#[cfg(unix)]
fn not_unicode() -> OsString {
    std::os::unix::ffi::OsStringExt::from_vec(vec![0xff])
}

#[cfg(windows)]
fn not_unicode() -> OsString {
    // A lone surrogate is valid for Windows but not for UTF-8.
    std::os::windows::ffi::OsStringExt::from_wide(&[0xd800])
}

#[test]
fn an_empty_environment_has_no_color() {
    tty(&[], OFF, Source::Default);
    piped(&[], OFF, Source::NotATerminal);
}

#[test]
fn an_empty_variable_counts_as_unset() {
    let empty = [
        ("NO_COLOR", ""),
        ("FORCE_COLOR", ""),
        ("CLICOLOR_FORCE", ""),
        ("CLICOLOR", ""),
        ("COLORTERM", ""),
        ("TERM", ""),
        ("TERM_PROGRAM", ""),
        ("CI", ""),
    ];
    tty(&empty, OFF, Source::Default);
    piped(&empty, OFF, Source::NotATerminal);
}

#[test]
fn any_no_color_value_disables_color() {
    for value in ["1", "0", "false", "true", " ", "anything"] {
        tty(
            &[("NO_COLOR", value), ("TERM", "xterm")],
            OFF,
            Source::NoColor,
        );
    }
}

#[test]
fn no_color_wins_over_every_forcing_variable() {
    for forcing in [
        ("FORCE_COLOR", "1"),
        ("FORCE_COLOR", "3"),
        ("FORCE_COLOR", "true"),
        ("CLICOLOR_FORCE", "1"),
        ("CLICOLOR", "1"),
    ] {
        tty(&[("NO_COLOR", "1"), forcing], OFF, Source::NoColor);
        piped(&[("NO_COLOR", "1"), forcing], OFF, Source::NoColor);
    }
}

#[test]
fn every_force_color_value_has_a_defined_level() {
    for (value, level) in [
        ("0", OFF),
        ("00", OFF),
        ("false", OFF),
        ("1", Ansi16),
        ("01", Ansi16),
        ("2", Ansi256),
        ("3", TrueColor),
        ("4", TrueColor),
        ("99999999999999999999999999", TrueColor),
        // Not numbers: color is forced, and nothing is detected here.
        ("true", Ansi16),
        ("yes", Ansi16),
        ("FALSE", Ansi16),
        ("-1", Ansi16),
        ("1.5", Ansi16),
        (" 3", Ansi16),
    ] {
        piped(&[("FORCE_COLOR", value)], level, Source::ForceColor);
        tty(&[("FORCE_COLOR", value)], level, Source::ForceColor);
    }
}

#[test]
fn a_numeric_force_color_is_exact_whatever_the_terminal_supports() {
    let truecolor = ("COLORTERM", "truecolor");
    piped(
        &[("FORCE_COLOR", "1"), truecolor],
        Ansi16,
        Source::ForceColor,
    );
    tty(
        &[("FORCE_COLOR", "3"), ("TERM", "dumb")],
        TrueColor,
        Source::ForceColor,
    );
}

#[test]
fn forcing_without_a_level_keeps_the_detected_level() {
    for forcing in [("FORCE_COLOR", "true"), ("CLICOLOR_FORCE", "1")] {
        let source = if forcing.0 == "FORCE_COLOR" {
            Source::ForceColor
        } else {
            Source::CliColorForce
        };
        for (term, level) in [
            ("linux", Ansi8),
            ("xterm", Ansi16),
            ("xterm-256color", Ansi256),
            ("xterm-kitty", TrueColor),
            ("dumb", Ansi16),
        ] {
            piped(&[forcing, ("TERM", term)], level, source);
        }
    }
}

#[test]
fn any_clicolor_force_value_but_zero_forces_color() {
    for value in ["1", "true", "false", "yes"] {
        piped(&[("CLICOLOR_FORCE", value)], Ansi16, Source::CliColorForce);
    }
}

#[test]
fn a_zero_clicolor_force_leaves_the_other_rules_in_charge() {
    piped(&[("CLICOLOR_FORCE", "0")], OFF, Source::NotATerminal);
    tty(
        &[("CLICOLOR_FORCE", "0"), ("TERM", "xterm")],
        Ansi16,
        Source::Term,
    );
}

#[test]
fn force_color_wins_over_the_clicolor_variables() {
    piped(
        &[("FORCE_COLOR", "0"), ("CLICOLOR_FORCE", "1")],
        OFF,
        Source::ForceColor,
    );
    piped(
        &[("FORCE_COLOR", "2"), ("CLICOLOR_FORCE", "1")],
        Ansi256,
        Source::ForceColor,
    );
    tty(
        &[("FORCE_COLOR", "1"), ("CLICOLOR", "0")],
        Ansi16,
        Source::ForceColor,
    );
}

#[test]
fn clicolor_force_wins_over_a_disabled_clicolor() {
    piped(
        &[("CLICOLOR_FORCE", "1"), ("CLICOLOR", "0")],
        Ansi16,
        Source::CliColorForce,
    );
}

#[test]
fn a_zero_clicolor_disables_color_on_a_terminal() {
    let variables = [("CLICOLOR", "0"), ("COLORTERM", "truecolor")];
    tty(&variables, OFF, Source::CliColorDisabled);
}

#[test]
fn an_enabled_clicolor_does_not_color_a_redirected_output() {
    piped(&[("CLICOLOR", "1")], OFF, Source::NotATerminal);
}

#[test]
fn a_redirected_output_has_no_color_whatever_the_terminal_supports() {
    for variable in [
        ("TERM", "xterm-256color"),
        ("COLORTERM", "truecolor"),
        ("TERM_PROGRAM", "iTerm.app"),
        ("CI", "true"),
    ] {
        piped(&[variable], OFF, Source::NotATerminal);
        check(
            &context(false, &[variable]).windows(true),
            OFF,
            Source::NotATerminal,
        );
    }
}

#[test]
fn each_term_value_maps_to_one_level() {
    for (term, level) in [
        ("dumb", OFF),
        ("unknown", OFF),
        ("xterm-mono", OFF),
        ("vt100", OFF),
        ("vt100-nav", OFF),
        ("vt220", OFF),
        ("vt50", OFF),
        ("vt52", OFF),
        ("vt61", OFF),
        ("vt200-8", OFF),
        ("vt300", OFF),
        ("vt320", OFF),
        ("vt340", OFF),
        ("vt420", OFF),
        ("vt510", OFF),
        ("vt520", OFF),
        ("dec-vt100", OFF),
        ("dec-vt400", OFF),
        ("vt100+", Ansi8),
        ("vt525", Ansi8),
        ("vt525-w", Ansi8),
        ("vte", Ansi16),
        ("linux", Ansi8),
        ("ansi", Ansi8),
        ("cygwin", Ansi8),
        ("xterm-8color", Ansi8),
        ("xterm", Ansi16),
        ("screen", Ansi16),
        ("tmux", Ansi16),
        ("rxvt-unicode", Ansi16),
        ("xterm-16color", Ansi16),
        ("something-new", Ansi16),
        ("xterm-256color", Ansi256),
        ("tmux-256color", Ansi256),
        ("putty-256", Ansi256),
        ("screen-256color-bce", Ansi256),
        ("screen-256color-s", Ansi256),
        ("xterm-direct", TrueColor),
        ("xterm-direct2", TrueColor),
        ("xterm-direct16", TrueColor),
        ("xterm-direct256", TrueColor),
        ("screen-truecolor", TrueColor),
        ("alacritty", TrueColor),
        ("foot", TrueColor),
        ("foot-extra", TrueColor),
        ("ghostty", TrueColor),
        ("xterm-ghostty", TrueColor),
        ("kitty", TrueColor),
        ("xterm-kitty", TrueColor),
        ("wezterm", TrueColor),
        ("contour", TrueColor),
        ("iterm2", TrueColor),
        ("mintty", TrueColor),
        ("rio", TrueColor),
        ("xterm-rio", TrueColor),
    ] {
        tty(&[("TERM", term)], level, Source::Term);
    }
}

#[test]
fn colorterm_announces_truecolor() {
    for value in ["truecolor", "24bit"] {
        tty(
            &[("COLORTERM", value), ("TERM", "xterm")],
            TrueColor,
            Source::ColorTerm,
        );
    }
}

#[test]
fn an_unsupported_colorterm_value_does_not_raise_the_level() {
    for value in ["1", "yes", "TrueColor"] {
        tty(
            &[("COLORTERM", value), ("TERM", "linux")],
            Ansi8,
            Source::Term,
        );
        tty(&[("COLORTERM", value)], Ansi16, Source::Hint);
    }
}

#[test]
fn a_colorless_term_wins_over_the_other_indicators() {
    let variables = [
        ("TERM", "dumb"),
        ("COLORTERM", "truecolor"),
        ("TERM_PROGRAM", "iTerm.app"),
        ("CI", "true"),
    ];
    tty(&variables, OFF, Source::Term);
}

#[test]
fn a_monochrome_dec_terminal_has_color_only_when_forced() {
    let vt320 = ("TERM", "vt320");
    tty(&[vt320, ("COLORTERM", "truecolor")], OFF, Source::Term);
    piped(
        &[vt320, ("FORCE_COLOR", "true")],
        Ansi16,
        Source::ForceColor,
    );
}

#[test]
fn an_empty_no_color_lets_force_color_apply() {
    piped(
        &[("NO_COLOR", ""), ("FORCE_COLOR", "1")],
        Ansi16,
        Source::ForceColor,
    );
}

#[test]
fn each_known_term_program_maps_to_one_level() {
    for (program, level) in [
        ("iTerm.app", TrueColor),
        ("WezTerm", TrueColor),
        ("ghostty", TrueColor),
        ("vscode", TrueColor),
        ("Apple_Terminal", Ansi256),
    ] {
        tty(&[("TERM_PROGRAM", program)], level, Source::TermProgram);
        tty(
            &[("TERM_PROGRAM", program), ("TERM", "xterm")],
            level,
            Source::TermProgram,
        );
    }
}

#[test]
fn an_unknown_term_program_leaves_term_in_charge() {
    let variables = [("TERM_PROGRAM", "tmux"), ("TERM", "screen-256color")];
    tty(&variables, Ansi256, Source::Term);
}

#[test]
fn an_unset_term_accepts_weaker_hints_outside_windows() {
    for hint in [("COLORTERM", "1"), ("CLICOLOR", "1"), ("CI", "true")] {
        tty(&[hint], Ansi16, Source::Hint);
    }
}

#[test]
fn ci_is_reported_unless_its_value_says_otherwise() {
    for (value, ci) in [
        ("true", true),
        ("1", true),
        ("woodpecker", true),
        ("false", false),
        ("0", false),
        ("", false),
    ] {
        assert_eq!(
            detect_with(&context(true, &[("CI", value)])).is_ci(),
            ci,
            "CI={value}"
        );
    }
    assert!(!detect_with(&Context::new()).is_ci());
}

#[test]
fn a_false_ci_is_not_a_color_hint() {
    tty(&[("CI", "false")], OFF, Source::Default);
    tty(&[("CI", "0")], OFF, Source::Default);
}

#[test]
fn a_windows_console_without_term_has_truecolor() {
    let windows = context(true, &[]).windows(true);
    check(&windows, TrueColor, Source::WindowsConsole);
}

#[test]
fn a_cygwin_term_has_no_color_only_on_windows() {
    let cygwin = context(true, &[("TERM", "cygwin")]);
    check(&cygwin, Ansi8, Source::Term);
    check(&cygwin.windows(true), OFF, Source::Term);
}

#[test]
fn a_value_that_is_not_unicode_still_counts_as_set() {
    let base = Context::new().terminal(true);
    check(
        &base.clone().var("NO_COLOR", not_unicode()),
        OFF,
        Source::NoColor,
    );
    check(
        &base.clone().var("FORCE_COLOR", not_unicode()),
        Ansi16,
        Source::ForceColor,
    );
    check(&base.var("TERM", not_unicode()), Ansi16, Source::Term);
}

#[test]
fn the_last_value_of_a_variable_replaces_the_previous_one() {
    let context = context(true, &[("NO_COLOR", "1"), ("TERM", "xterm")]).var("NO_COLOR", "");
    check(&context, Ansi16, Source::Term);
}

/// Settings that disable color, force it or choose a level.
const EVERY_SETTING: [(&str, &str); 7] = [
    ("NO_COLOR", "1"),
    ("FORCE_COLOR", "0"),
    ("FORCE_COLOR", "3"),
    ("FORCE_COLOR", "true"),
    ("CLICOLOR_FORCE", "1"),
    ("CLICOLOR", "0"),
    ("CI", "true"),
];

#[test]
fn a_never_choice_wins_over_every_variable() {
    for setting in EVERY_SETTING {
        for terminal in [true, false] {
            let context = context(terminal, &[setting, ("COLORTERM", "truecolor")]);
            check(&context.choice(ColorChoice::Never), OFF, Source::Choice);
        }
    }
}

#[test]
fn an_always_choice_wins_over_every_variable() {
    for setting in EVERY_SETTING {
        for terminal in [true, false] {
            let context = context(terminal, &[setting, ("TERM", "xterm-256color")]);
            check(
                &context.choice(ColorChoice::Always),
                Ansi256,
                Source::Choice,
            );
        }
    }
}

#[test]
fn an_always_choice_keeps_the_detected_level_and_has_color_on_any_terminal() {
    for (term, level) in [
        ("linux", Ansi8),
        ("xterm", Ansi16),
        ("xterm-kitty", TrueColor),
        ("dumb", Ansi16),
        ("vt320", Ansi16),
    ] {
        let context = context(false, &[("TERM", term)]);
        check(&context.choice(ColorChoice::Always), level, Source::Choice);
    }
    check(
        &Context::new().choice(ColorChoice::Always),
        Ansi16,
        Source::Choice,
    );
}

#[test]
fn an_auto_choice_leaves_the_variables_in_charge() {
    let context = context(true, &[("NO_COLOR", "1")]).choice(ColorChoice::Auto);
    check(&context, OFF, Source::NoColor);
    assert_eq!(
        Context::new(),
        Context::new().choice(ColorChoice::default())
    );
}

#[test]
fn a_refusing_console_removes_color_from_an_automatic_result() {
    for variables in [&[("TERM", "xterm")][..], &[("COLORTERM", "truecolor")]] {
        let support = refused(detect_with(&context(true, variables)));
        assert_eq!(
            (support.level(), support.source()),
            (OFF, Source::UnsupportedConsole)
        );
        assert!(support.is_terminal());
    }
}

#[test]
fn a_refusing_console_does_not_change_a_forced_result() {
    for context in [
        context(true, &[("FORCE_COLOR", "2")]),
        context(true, &[("CLICOLOR_FORCE", "1")]),
        context(true, &[]).choice(ColorChoice::Always),
    ] {
        let support = detect_with(&context);
        assert_eq!(refused(support), support);
    }
}

#[test]
fn a_result_reports_whether_the_output_is_a_terminal() {
    assert!(detect_with(&context(true, &[])).is_terminal());
    assert!(!detect_with(&context(false, &[])).is_terminal());
}

#[test]
fn levels_are_ordered_by_capability() {
    assert!([OFF, Ansi8, Ansi16, Ansi256, TrueColor].is_sorted());
    assert_eq!(ColorLevel::default(), OFF);
}
