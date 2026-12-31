//! The choice recorded for the process.
//!
//! It has its own test binary, because recording a choice affects every detection in a process.

use std::io::IsTerminal;

use console_colors::{
    ColorChoice, Context, Source, Stream, detect, detect_stream, detect_with, set_color_choice,
};

/// One test, so that no other test can record a choice between two assertions.
/// The assertions hold whatever the environment of the machine is.
#[test]
fn the_last_recorded_choice_applies_to_every_later_detection() {
    set_color_choice(ColorChoice::Always);
    set_color_choice(ColorChoice::Never);
    for support in [
        detect(),
        detect_stream(Stream::Stdout),
        detect_stream(Stream::Stderr),
        // An output other than stdout and stderr.
        detect_with(&Context::from_env().terminal(true)),
    ] {
        assert!(!support.has_color());
        assert_eq!(support.source(), Source::Choice);
    }

    set_color_choice(ColorChoice::Always);
    for stream in [Stream::Stdout, Stream::Stderr] {
        let support = detect_stream(stream);
        assert!(support.has_color());
        assert_eq!(support.source(), Source::Choice);
    }
    // A described context does not depend on the process.
    assert_ne!(detect_with(&Context::new()).source(), Source::Choice);

    set_color_choice(ColorChoice::Auto);
    let terminal = std::io::stdout().is_terminal();
    let automatic = detect_with(&Context::from_env().terminal(terminal));
    let detected = detect();
    // Only `detect()` asks the console, so a Windows console that refuses ANSI sequences changes its result.
    if detected.source() == Source::UnsupportedConsole {
        assert!(automatic.has_color());
    } else {
        assert_eq!(detected, automatic);
    }
    assert_ne!(automatic.source(), Source::Choice);
}
