//! Universal terminal color detection for Rust.
//!
//! This library tells an application how many colors it can write to an output.
//! It does not style text or write escape sequences, so it works with any terminal library.
//!
//! ```
//! use console_colors::ColorLevel;
//!
//! let message = match console_colors::detect().level() {
//!     ColorLevel::None => "plain text",
//!     ColorLevel::Ansi8 | ColorLevel::Ansi16 => "basic colors",
//!     ColorLevel::Ansi256 => "256 colors",
//!     ColorLevel::TrueColor => "24-bit colors",
//! };
//! println!("{message}");
//! ```
//!
//! # Precedence
//!
//! An empty variable counts as unset, including `NO_COLOR=`.
//! The first matching rule decides:
//!
//! 1. The [`ColorChoice`] of the user, recorded or given to [`detect_stream_with_choice`]:
//!    - [`Never`](ColorChoice::Never): no color.
//!    - [`Always`](ColorChoice::Always): color is forced at the detected level,
//!      or with 16 colors when the detected level is no color.
//!    - [`Auto`](ColorChoice::Auto), the default: the next rules apply.
//! 2. `NO_COLOR` set to any other value, including `0` and `false`: no color.
//! 3. `FORCE_COLOR`:
//!    - A number, written with digits only, sets an exact level whatever the terminal supports:
//!      `0` is no color, `1` is 16 colors, `2` is 256 colors, and `3` or more is truecolor.
//!    - `false`: no color.
//!      This is an extension of this crate's policy, and only the lowercase spelling is recognized.
//!    - Any other value, such as `true` or `yes`: color is forced at the detected level,
//!      or with 16 colors when the detected level is no color.
//! 4. `CLICOLOR_FORCE` set to a value other than `0`: same as `FORCE_COLOR=true`.
//! 5. `CLICOLOR=0`: no color.
//! 6. The output is not a terminal: no color, including in CI.
//! 7. The detected level.
//!
//! ## Detected level
//!
//! The first matching rule decides:
//!
//! 1. `TERM` is one of the following: no color.
//!    - `dumb`, `unknown` or `*-mono`.
//!    - A DEC terminal, named `vt` or `dec-vt` followed by a digit, such as `vt52` or `vt320`.
//!      `vt100+`, `vt525` and `vt525-w` are the exceptions, because terminfo gives them colors.
//!    - `cygwin` on Windows.
//! 2. `COLORTERM` is `truecolor` or `24bit`: truecolor.
//! 3. `TERM` is `*-direct`, `xterm-direct*`, `*-truecolor`, `alacritty`, `contour`, `foot`, `foot-extra`,
//!    `ghostty`, `iterm2`, `kitty`, `mintty`, `rio`, `wezterm`, `xterm-ghostty`, `xterm-kitty`
//!    or `xterm-rio`: truecolor.
//! 4. `TERM_PROGRAM`:
//!    - `iTerm.app`, `WezTerm`, `ghostty` or `vscode`: truecolor.
//!    - `Apple_Terminal`: 256 colors.
//! 5. `TERM` ends in `256` or contains `256color`, such as `screen-256color-bce`: 256 colors.
//! 6. `TERM` is `linux`, `ansi`, `cygwin`, `vt100+`, `vt525`, `vt525-w` or `*-8color`: 8 colors.
//! 7. Any other `TERM`: 16 colors.
//! 8. `TERM` is unset on Windows: truecolor.
//! 9. `TERM` is unset elsewhere: 16 colors when `COLORTERM` is set, `CLICOLOR` is set to a value
//!    other than `0`, or `CI` is active, otherwise no color.
//!
//! `CI` is active when it is set to anything except `0` or `false`.
//!
//! # Edge cases
//!
//! - Values are case-sensitive and are not trimmed.
//! - A value that is not valid UTF-8 is set but matches no known value.
//! - Because `NO_COLOR` wins, a user who exports it must clear it to force color:
//!   `NO_COLOR= FORCE_COLOR=1 command`.
//!   The [CLICOLOR page](https://bixense.com/clicolors/) gives `NO_COLOR` the same priority,
//!   and the example code of [force-color.org](https://force-color.org/) does the opposite.
//! - [force-color.org](https://force-color.org/) says that any non-empty `FORCE_COLOR` forces color.
//!   Here, `0` and `false` disable it.
//! - A CI job that displays colored logs without a terminal needs `FORCE_COLOR`, `CLICOLOR_FORCE`
//!   or [`ColorChoice::Always`].
//!
//! # Application options
//!
//! An application with a `--color` option or a color setting records it with [`set_color_choice`],
//! so that every library that detects colors with this crate follows it.
//! Only the application records the choice, never a library.
//! [no-color.org](https://no-color.org/) says that command-line arguments should override `NO_COLOR`.
//!
//! A library with a color setting for its own output passes it to [`detect_stream_with_choice`],
//! which does not change the recorded choice.
//!
//! With the `clap` feature of this crate, `ColorArgs` adds `--color` and `--no-color` to a `clap` command.
//! `--color` is [`ColorChoice::Always`], `--no-color` is [`ColorChoice::Never`],
//! and neither is [`ColorChoice::Auto`]. Giving both is an argument error.
//!
//! ```rust,no_run
//! #[derive(clap::Parser)]
//! struct Cli {
//!     #[command(flatten)]
//!     color: console_colors::ColorArgs,
//! }
//!
//! let cli: Cli = console_colors::parse();
//! ```
//!
//! `parse` replaces `Cli::parse()`. It records the choice,
//! and the help and argument errors that `clap` prints while it parses follow the choice too.
//! An application that changes the command or how it is parsed uses `clap` directly,
//! then gives the error to `exit_with_clap_error`, as in the
//! [`clap_advanced` example](https://github.com/noirbizarre/console-colors/blob/main/examples/clap_advanced.rs).
//!
//! The feature also converts [`ColorChoice`] from and to `clap::ColorChoice` with `into()`,
//! for an application that declares its own option.
//! The feature is not enabled by default, and the crate has no dependencies without it.
//!
//! The [`console` example](https://github.com/noirbizarre/console-colors/blob/main/examples/console.rs)
//! shows how to apply the result to `console`.
//!
//! # Windows
//!
//! A Windows console interprets ANSI sequences only when virtual terminal processing is enabled.
//! [`detect`], [`detect_stream`] and [`detect_stream_with_choice`] enable it,
//! so this changes the mode of the console:
//!
//! - only for the stream they check, when it is a console and the result has color;
//! - also when a variable or the [`ColorChoice`] forces color;
//! - without restoring the previous mode, because the application writes color afterwards.
//!
//! When the console refuses the mode, an automatic result has no color and its source is
//! [`Source::UnsupportedConsole`]. A forced result does not change.
//!
//! A terminal such as Git Bash is not a Windows console: it keeps its colors and nothing is changed.
//!
//! [`detect_with`] never changes a console, because it only depends on its [`Context`].
//! An application that uses it to write to another console must enable the mode itself.

#![warn(missing_docs)]
// Calling the console functions of Windows is the only use of `unsafe`.
#![cfg_attr(not(windows), forbid(unsafe_code))]
#![cfg_attr(windows, deny(unsafe_code))]

#[cfg(feature = "clap")]
mod args;
mod choice;
mod color;
mod context;
mod detect;
#[cfg(windows)]
#[allow(unsafe_code)]
mod windows;

#[cfg(feature = "clap")]
pub use args::{ColorArgs, exit_with_clap_error, parse};
pub use choice::{ColorChoice, set_color_choice};
pub use color::{ColorLevel, ColorSupport, Source};
pub use context::{Context, Stream};
pub use detect::{detect, detect_stream, detect_stream_with_choice, detect_with};

// Compiles the README examples with the documentation tests, so they cannot go stale.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
