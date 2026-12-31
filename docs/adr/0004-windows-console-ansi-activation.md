# 0004. Enable ANSI sequences in Windows consoles during stream detection

## Status

Accepted. Decided on 2026-12-31 for [issue #5](https://github.com/noirbizarre/console-colors/issues/5),
in [pull request #6](https://github.com/noirbizarre/console-colors/pull/6).

## Context

A Windows console interprets ANSI sequences only when virtual terminal processing is enabled.
A user could see escape codes instead of colors when an application only relied on `console-colors`,
and every library and application would have had to enable the mode itself
([issue #5](https://github.com/noirbizarre/console-colors/issues/5)).

## Decision

`detect()` and `detect_stream()` enable ANSI sequences for the stream they check,
when that stream is a console and the result has color.
This includes a result that a variable or the color choice forces.

- Each stream is handled separately, because one can be redirected while the other is not.
- A stream that is not a console, such as a file or Git Bash, keeps its color and nothing is changed.
- When a console refuses the mode, an automatic result has no color,
  with the source `Source::UnsupportedConsole`.
- A forced result does not change, because the user asked for color whatever the output can do.
- The previous console mode is not restored, because the application writes color after the detection.
- `detect_with()` never changes a console, because it only depends on its [`Context`](0005-detection-context.md).

## Consequences

- Detection can change the state of the console, which is the only change that the library makes.
- An application needs no separate step for stdout and stderr.
- An application that uses `detect_with()` to write to another console must enable the mode itself.
- The crate calls Windows functions, so `unsafe` code is allowed in [one module](../../src/windows.rs).

## Alternatives considered

- Leave the activation to each library and application.
  Users could then see escape codes ([issue #5](https://github.com/noirbizarre/console-colors/issues/5)).
- Reuse the function of `console`. It is private,
  and the public detection of `console` skips the activation when `NO_COLOR` is present, even if it is empty.
- Use `anstyle_query::windows::enable_ansi_colors`. It starts with stdout and stops at the first failure,
  so stderr is not enabled when stdout is redirected.
- Depend on `windows-sys` to call the Windows functions.
  See [0002](0002-no-runtime-dependencies.md).

## Later changes and clarifications

- [Pull request #7](https://github.com/noirbizarre/console-colors/pull/7) documented that `detect()` can change
  the console mode, and corrected a test that did not accept a console that refuses the mode.
- [Pull request #10](https://github.com/noirbizarre/console-colors/pull/10) added `detect_stream_with_choice()`,
  which enables ANSI sequences in the same way, including when its choice forces color despite `NO_COLOR`.
  See [0003](0003-color-choice.md).
