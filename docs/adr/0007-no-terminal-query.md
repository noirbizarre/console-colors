# 0007. Do not query the terminal to detect colors

## Status

Accepted. Decided on 2026-12-31 for [issue #14](https://github.com/noirbizarre/console-colors/issues/14).

## Context

An application can write a request to the terminal and read the reply from its input.
[Issue #14](https://github.com/noirbizarre/console-colors/issues/14) asked whether detection should do it.

The main benefit is for a user connected over SSH, where `COLORTERM` is
[not forwarded by default](https://github.com/termstandard/colors/blob/39e7c43d09c0180282f3f3a38b2515bf7f9cf50d/README.md#checking-for-colorterm).
With `TERM=xterm-256color`, this user gets 256 colors in a terminal that displays truecolor.

Two [requests](https://invisible-island.net/xterm/ctlseqs/ctlseqs.html) can report truecolor:

- DECRQSS returns the current style. The application first sets an RGB color, then checks that the reply contains it.
- XTGETTCAP returns a capability by name, such as `RGB` or the number of colors.

A positive reply confirms truecolor. A negative or missing reply does not prove that the terminal lacks it:

| Terminal | Result | Source |
| --- | --- | --- |
| kitty | Replies to DECRQSS with the current style | [Code](https://github.com/kovidgoyal/kitty/blob/2ce004b43baea1a265f625703eadbc58c356dd07/kitty/screen.c) |
| foot | Replies to DECRQSS with the current style | [Code](https://codeberg.org/dnkl/foot/src/branch/master/dcs.c) |
| VTE, such as GNOME Terminal | Replies to DECRQSS with the current style | [Code](https://github.com/GNOME/vte/blob/ab9abfb85069fc30ed820a586dca4a65db52c368/src/vteseq.cc) |
| Windows Terminal | Replies to DECRQSS with the current style | [Code](https://github.com/microsoft/terminal/blob/1d425d295a6ea8913dad6ac5af5e7da5d65259e8/src/terminal/adapter/adaptDispatch.cpp) |
| xterm.js, such as VS Code | Always replies to DECRQSS with the default style, without the color | [Code](https://github.com/xtermjs/xterm.js/blob/196f7bca6f8c60137c8ee7dbfdbb7859c5b2fe7b/src/common/InputHandler.ts) |
| WezTerm | Rejects DECRQSS for the style | [Code](https://github.com/wezterm/wezterm/blob/5bd1a6af071cb65279e1bd0bd2aa2b455adb0050/term/src/terminalstate/performer.rs) |
| tmux 3.8b | Rejects DECRQSS for the style, does not reply to XTGETTCAP for `RGB`, and sets `COLORTERM=truecolor` | Tested on 2026-12-31 |
| Alacritty | Ignores both requests | [Code of its parser](https://github.com/alacritty/vte/blob/ddc8a77d085e0ff04782687e0a1ae1483d4d946f/src/ansi.rs) |
| Terminal.app, Warp | Did not reply to a DECRQSS request for another setting, or to an XTGETTCAP request | [DECRQSS](https://terminfo-dev.pages.dev/device/decrqss) and [XTGETTCAP](https://terminfo-dev.pages.dev/device/xtgettcap) tests of terminfo.dev |

## Decision

Detection does not query the terminal, and the crate offers no function that does.
This confirms the choice of [0001](0001-terminal-color-detection-strategy.md), which had left the question open.

- A query acts on the terminal of the user, and any library that detects colors could trigger it.
  The application has to turn off line input and echo, then read the input.
  It can receive keys that the user typed, or compete with another thread that reads the input.
- A process in the background that changes the terminal settings
  [is suspended by default](https://pubs.opengroup.org/onlinepubs/9799919799/functions/tcsetattr.html).
- A user whose terminal does not reply waits for a time limit.
  The default is 100 ms in [`termprofile`](https://docs.rs/crate/termprofile/0.2.6/source/src/query.rs)
  and 1 second in
  [`terminal-colorsaurus`](https://docs.rs/terminal-colorsaurus/1.0.3/terminal_colorsaurus/feature_detection/index.html).
- The current rules would still be needed for the terminals that do not report truecolor.

## Consequences

- Detection reads nothing from the input and never waits for the terminal.
- A user connected over SSH with `TERM=xterm-256color` keeps 256 colors, unless they
  [forward `COLORTERM`](https://github.com/termstandard/colors/blob/39e7c43d09c0180282f3f3a38b2515bf7f9cf50d/README.md#checking-for-colorterm)
  or set `FORCE_COLOR=3`. `FORCE_COLOR` also colors redirected output.
- An application that already controls the terminal can send its own query,
  for example with [`termprofile`](https://crates.io/crates/termprofile).

## Alternatives considered

- Query the terminal during detection, after every setting of the user and only when the output is a terminal.
  - The query would run when no variable announces truecolor.
  - With a redirected output, or in a CI job without a terminal, the result would not change.
  - A Windows console without `TERM` already gets truecolor, so the query would add little.
  - [`detect_with()`](0005-detection-context.md) could not run it, because it only depends on its `Context`.
- Offer the query as a separate function, that an application calls explicitly.
  It keeps `detect()` free of side effects, but not the maintenance cost.
  Without a dependency ([0002](0002-no-runtime-dependencies.md)), the crate would have to declare
  the terminal functions of each Unix system, with `unsafe` code outside `src/windows.rs`.

GNU Screen, macOS terminals and a live Windows console were not tested.
