# 0006. Do not read terminfo to detect colors

## Status

Accepted. Decided on 2026-12-31 for [issue #12](https://github.com/noirbizarre/console-colors/issues/12).

## Context

Detection gets the color level of a terminal from environment variables and a list of `TERM` names
([0001](0001-terminal-color-detection-strategy.md)).
terminfo is a database that describes terminals by their `TERM` name, including their number of colors.
[Issue #12](https://github.com/noirbizarre/console-colors/issues/12) asked whether reading it gives users
a more accurate level.

The `TERM` rules of [version 0.2.0](https://github.com/noirbizarre/console-colors/blob/3c0b120/src/detect.rs)
were compared with the 2,902 names, aliases included, of the ncurses 6.6 database on Arch Linux:

| `TERM` | Level in 0.2.0 | Level from terminfo |
| --- | --- | --- |
| `xterm-256color`, `tmux-256color` | 256 colors | 256 colors |
| `linux` | 8 colors | 8 colors |
| `dumb` | No color | No color |
| `alacritty`, `foot`, `ghostty`, `kitty`, `wezterm` | Truecolor | 256 colors |
| `xterm`, `screen`, `konsole`, `vte` | 16 colors | 8 colors |
| `contour`, `iterm2`, `mintty`, `rio`, `screen-256color-bce` | 16 colors | 256 colors |
| `xterm-direct2`, `xterm-direct16` | 16 colors | Truecolor |
| 2,174 names, mostly hardware terminals such as `wy50` | 16 colors | No color |

terminfo tells a terminal without color from one with 8, 16 or 256 colors.
It does not reliably tell that a terminal has truecolor:

- The `*-direct` entries declare it, with 16,777,216 colors and the
  [`RGB` capability](https://invisible-island.net/ncurses/man/user_caps.5.html).
- The `xterm-kitty` entry that kitty installs declares 256 colors and `Tc`, which is not a standard capability.
- The other entries of truecolor terminals in the table above only declare 256 colors.

## Decision

Detection does not read terminfo, not as a fallback and not as an optional feature.
When a `TERM` name gets the wrong level, the name is corrected in the detection rules.

- `COLORTERM` and the list of truecolor names would still be needed.
- The names of current terminals that terminfo describes better than version 0.2.0 are few enough to list.
- The same `TERM` would get different levels on different machines, because the databases differ.

## Consequences

- The same variables give the same level on every machine with the same operating system,
  with or without a terminfo database.
- A user of a hardware terminal without color, other than the DEC terminals, gets 16 colors
  unless they set `NO_COLOR` or `TERM=dumb`.
- A new terminal with its own `TERM` name gets 16 colors until its name is added, unless it sets `COLORTERM`.
- terminfo remains a reference for contributors who add a `TERM` name.

## Alternatives considered

- Read terminfo only when the other hints are inconclusive.
  The result depends on the installed database, which can be missing, incomplete or old:
  - The `busybox:1.37` image has no database.
  - The `ubuntu:24.04` and `rust:trixie` images have 45 entries each,
    without `alacritty`, `foot`, `ghostty`, `kitty` or `wezterm`.
  - An `xterm` entry with 8 colors would lower the level of terminals that display 16.
  - A missing entry would still need the current rules.
- Read terminfo behind an optional Cargo feature.
  It has the same limits, and two applications in the same terminal could get different levels.
- Depend on one of the crates in the table below, which [0002](0002-no-runtime-dependencies.md) does not allow.
- Read the database files with the standard library.
  This needs no dependency, but the crate would maintain a parser and the search for the database,
  and a [`Context`](0005-detection-context.md) would have to hold the content of the entry.

Each of these crates looks for the database in a fixed list of directories, and in the one that `TERMINFO` gives:

| Crate | Release date | License | Normal dependencies |
| --- | --- | --- | --- |
| [`terminfo` 0.9.0](https://crates.io/crates/terminfo/0.9.0) | 2024-05-08 | WTFPL | `fnv`, `nom`, `phf` |
| [`termini` 1.0.0](https://crates.io/crates/termini/1.0.0) | 2023-05-02 | MIT | `home` |
| [`term` 1.2.1](https://crates.io/crates/term/1.2.1) | 2025-12-06 | MIT or Apache-2.0 | `windows-sys`, on Windows |
| [`terminfo-lean` 0.1.2](https://crates.io/crates/terminfo-lean/0.1.2) | 2025-12-28 | MIT or Apache-2.0 | `thiserror` |

The database on macOS was not examined. On Windows, a console does not set `TERM`, so there is no name to look up.
