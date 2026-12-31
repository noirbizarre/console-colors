//! Lets a Windows console interpret ANSI sequences.
//!
//! The only module with `unsafe` code.
//! The two functions are declared here, so that the crate needs no dependency.

use std::io;
use std::os::windows::io::{AsRawHandle, RawHandle};

use crate::Stream;

/// Without it, a console ignores control sequences even with virtual terminal processing.
const ENABLE_PROCESSED_OUTPUT: u32 = 0x0001;
const ENABLE_VIRTUAL_TERMINAL_PROCESSING: u32 = 0x0004;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetConsoleMode(console: RawHandle, mode: *mut u32) -> i32;
    fn SetConsoleMode(console: RawHandle, mode: u32) -> i32;
}

/// Enables ANSI sequences on one stream, and returns `false` when its console refuses them.
///
/// A stream that is not a console, such as a file or the pipe of Git Bash, has nothing to enable.
/// The previous mode is not restored, because the application writes color after this returns.
pub(crate) fn enable_ansi(stream: Stream) -> bool {
    // One stream only: the other can be redirected, or left without color on purpose.
    let handle = match stream {
        Stream::Stdout => io::stdout().as_raw_handle(),
        Stream::Stderr => io::stderr().as_raw_handle(),
    };

    let mut mode = 0;
    // SAFETY: `mode` is valid for writes, and an invalid handle only makes the call fail.
    if unsafe { GetConsoleMode(handle, &raw mut mode) } == 0 {
        return true;
    }

    let wanted = mode | ENABLE_PROCESSED_OUTPUT | ENABLE_VIRTUAL_TERMINAL_PROCESSING;
    // SAFETY: the call only takes values, and an invalid handle only makes it fail.
    wanted == mode || unsafe { SetConsoleMode(handle, wanted) } != 0
}
