//! The choice a user made in the application, such as with `--color` or `--no-color`.

use std::sync::atomic::{AtomicU8, Ordering};

/// Whether the user of an application asked for color.
///
/// The application records it with [`set_color_choice`].
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ColorChoice {
    /// Follow the environment and the terminal.
    #[default]
    Auto,
    /// Use color at the detected level, or with 16 colors when the detected level is no color.
    ///
    /// Applies even when the output is not a terminal.
    Always,
    /// Use no color.
    Never,
}

/// The choice of the process.
///
/// A library cannot receive the option of the application that uses it, so the value is global.
static RECORDED: AtomicU8 = AtomicU8::new(ColorChoice::Auto as u8);

/// Records the choice of the user for every later detection in the process.
///
/// Only an application should call it, never a library: a library would override the user.
///
/// Call it before the first detection, because a [`ColorSupport`](crate::ColorSupport) that is
/// already stored does not change.
/// The last call wins, so an application can apply its configuration file and then its option.
///
/// Two incompatible versions of this crate in one application each hold their own choice.
/// `cargo tree --duplicates` lists them.
///
/// ```
/// use console_colors::{ColorChoice, Source, set_color_choice};
///
/// set_color_choice(ColorChoice::Never);
///
/// assert_eq!(console_colors::detect().source(), Source::Choice);
/// ```
pub fn set_color_choice(choice: ColorChoice) {
    // Relaxed is enough: the value stands alone and publishes no other memory.
    RECORDED.store(choice as u8, Ordering::Relaxed);
}

/// The choice recorded for the process.
pub(crate) fn recorded() -> ColorChoice {
    match RECORDED.load(Ordering::Relaxed) {
        value if value == ColorChoice::Always as u8 => ColorChoice::Always,
        value if value == ColorChoice::Never as u8 => ColorChoice::Never,
        _ => ColorChoice::Auto,
    }
}
