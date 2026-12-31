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
//! An empty variable counts as unset.
//! The first matching rule decides:
//!
//! 1. `NO_COLOR` set to any value, including `0`: no color.
//! 2. `FORCE_COLOR`:
//!    - `0` or `false`: no color.
//!    - `1`, `2`, `3`: exactly 16 colors, 256 colors or truecolor.
//!      A larger number counts as `3`.
//!    - `true` or any other value: color is forced at the detected level,
//!      or with 16 colors when the detected level is no color.
//! 3. `CLICOLOR_FORCE` set to anything except `0`: same as `FORCE_COLOR=true`.
//! 4. `CLICOLOR=0`: no color.
//! 5. The output is not a terminal: no color, including in CI.
//! 6. The detected level.
//!
//! ## Detected level
//!
//! The first matching rule decides:
//!
//! 1. `TERM` is `dumb`, `unknown`, `*-mono`, `vt1*` or `vt2*`, or `cygwin` on Windows: no color.
//! 2. `COLORTERM` is `truecolor` or `24bit`: truecolor.
//! 3. `TERM` is `*-direct`, `*-truecolor`, `alacritty`, `foot`, `foot-extra`, `ghostty`, `kitty`,
//!    `wezterm`, `xterm-ghostty` or `xterm-kitty`: truecolor.
//! 4. `TERM_PROGRAM`:
//!    - `iTerm.app`, `WezTerm`, `ghostty` or `vscode`: truecolor.
//!    - `Apple_Terminal`: 256 colors.
//! 5. `TERM` ends in `256` or `256color`: 256 colors.
//! 6. `TERM` is `linux`, `ansi`, `cygwin` or `*-8color`: 8 colors.
//! 7. Any other `TERM`: 16 colors.
//! 8. `TERM` is unset on Windows: truecolor.
//! 9. `TERM` is unset elsewhere: 16 colors when `COLORTERM` is set, `CLICOLOR` is not `0`
//!    or `CI` is active, otherwise no color.
//!
//! `CI` is active when it is set to anything except `0` or `false`.
//!
//! # Edge cases
//!
//! - Values are case-sensitive and are not trimmed.
//! - A value that is not valid UTF-8 is set but matches no known value.
//! - Because `NO_COLOR` wins, a user who exports it must clear it to force color:
//!   `NO_COLOR= FORCE_COLOR=1 command`.
//! - A CI job that displays colored logs without a terminal needs `FORCE_COLOR` or `CLICOLOR_FORCE`.
//!
//! # Application options
//!
//! A `--color` option or a configuration file should take priority over this library:
//! apply it first, and call the library only for the automatic choice.
//!
//! # Windows
//!
//! The library does not change the console mode.
//! An application that writes ANSI sequences must enable virtual terminal processing,
//! which many terminal libraries do.

#![warn(missing_docs)]
#![forbid(unsafe_code)]

mod color;
mod context;
mod detect;

pub use color::{ColorLevel, ColorSupport, Source};
pub use context::{Context, Stream};
pub use detect::{detect, detect_stream, detect_with};

// Compiles the README examples with the documentation tests, so they cannot go stale.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
