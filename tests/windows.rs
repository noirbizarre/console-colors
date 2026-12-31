//! Detection enables ANSI sequences in real Windows consoles.
//!
//! It has its own test binary, because it replaces the standard streams and the environment of the process.

#![cfg(windows)]

use std::ptr;

use console_colors::{
    ColorChoice, Context, Source, Stream, detect_stream, detect_stream_with_choice, detect_with,
    set_color_choice,
};
use windows_sys::Win32::Foundation::{GENERIC_READ, GENERIC_WRITE, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{FILE_SHARE_READ, FILE_SHARE_WRITE};
use windows_sys::Win32::System::Console::{
    AllocConsole, CONSOLE_TEXTMODE_BUFFER, CreateConsoleScreenBuffer, ENABLE_PROCESSED_OUTPUT,
    ENABLE_VIRTUAL_TERMINAL_PROCESSING, ENABLE_WRAP_AT_EOL_OUTPUT, GetConsoleMode, GetStdHandle,
    STD_ERROR_HANDLE, STD_HANDLE, STD_OUTPUT_HANDLE, SetConsoleMode, SetStdHandle,
};

/// The mode of a console that does not interpret ANSI sequences.
const PLAIN: u32 = ENABLE_PROCESSED_OUTPUT | ENABLE_WRAP_AT_EOL_OUTPUT;

/// A console screen buffer that stands for a standard stream until it is dropped.
struct Console {
    stream: STD_HANDLE,
    previous: HANDLE,
    buffer: HANDLE,
}

impl Console {
    fn replace(stream: STD_HANDLE) -> Self {
        // SAFETY: every pointer is null where the function allows it.
        unsafe {
            let buffer = CreateConsoleScreenBuffer(
                GENERIC_READ | GENERIC_WRITE,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                ptr::null(),
                CONSOLE_TEXTMODE_BUFFER,
                ptr::null(),
            );
            assert_ne!(buffer, INVALID_HANDLE_VALUE, "no console screen buffer");
            let previous = GetStdHandle(stream);
            assert_ne!(SetStdHandle(stream, buffer), 0);
            Self {
                stream,
                previous,
                buffer,
            }
        }
    }

    fn reset(&self) {
        // SAFETY: the buffer is open until the process ends.
        assert_ne!(unsafe { SetConsoleMode(self.buffer, PLAIN) }, 0);
    }

    fn interprets_ansi(&self) -> bool {
        let mut mode = 0;
        // SAFETY: `mode` is valid for writes.
        assert_ne!(unsafe { GetConsoleMode(self.buffer, &raw mut mode) }, 0);
        mode & ENABLE_VIRTUAL_TERMINAL_PROCESSING != 0
    }
}

impl Drop for Console {
    fn drop(&mut self) {
        // So that the test harness can write its report, even after a failed assertion.
        // SAFETY: it restores the handle that the stream had.
        unsafe { SetStdHandle(self.stream, self.previous) };
    }
}

/// One test, so that nothing else uses the streams or the environment while it runs.
#[test]
fn detection_enables_ansi_only_on_the_console_of_the_detected_stream() {
    // SAFETY: this binary has one test, so no other thread reads the environment.
    unsafe {
        for name in [
            "CI",
            "CLICOLOR",
            "CLICOLOR_FORCE",
            "COLORTERM",
            "FORCE_COLOR",
            "TERM",
            "TERM_PROGRAM",
        ] {
            std::env::remove_var(name);
        }
        // Empty, so it must not prevent the activation.
        std::env::set_var("NO_COLOR", "");
    }
    // A test runner can start a process without a console. The call fails when there is one.
    // SAFETY: the function has no argument.
    unsafe { AllocConsole() };
    let stdout = Console::replace(STD_OUTPUT_HANDLE);
    let stderr = Console::replace(STD_ERROR_HANDLE);
    let reset = || {
        stdout.reset();
        stderr.reset();
    };

    reset();
    assert!(detect_stream(Stream::Stderr).has_color());
    assert!(stderr.interprets_ansi());
    assert!(!stdout.interprets_ansi());

    reset();
    assert!(detect_stream(Stream::Stdout).has_color());
    assert!(stdout.interprets_ansi());
    assert!(!stderr.interprets_ansi());

    // A mode that is already enabled stays enabled.
    assert!(detect_stream(Stream::Stdout).has_color());
    assert!(stdout.interprets_ansi());

    reset();
    set_color_choice(ColorChoice::Never);
    assert!(!detect_stream(Stream::Stdout).has_color());
    assert!(!stdout.interprets_ansi());

    set_color_choice(ColorChoice::Always);
    let forced = detect_stream(Stream::Stdout);
    assert_eq!(forced.source(), Source::Choice);
    assert!(stdout.interprets_ansi());

    reset();
    assert!(detect_with(&Context::from_env().terminal(true)).has_color());
    assert!(!stdout.interprets_ansi());
    assert!(!stderr.interprets_ansi());

    // A forced call enables its stream when `NO_COLOR` keeps the automatic detection from doing it.
    set_color_choice(ColorChoice::Auto);
    // SAFETY: this binary has one test, so no other thread reads the environment.
    unsafe { std::env::set_var("NO_COLOR", "1") };
    reset();
    assert!(!detect_stream(Stream::Stderr).has_color());
    assert!(!detect_stream_with_choice(Stream::Stderr, ColorChoice::Never).has_color());
    assert!(!stderr.interprets_ansi());
    assert!(detect_stream_with_choice(Stream::Stderr, ColorChoice::Always).has_color());
    assert!(stderr.interprets_ansi());
    assert!(!stdout.interprets_ansi());
}
