# 0003. Record a color choice for the process, and accept one for a single call

## Status

Accepted. The choice of the process was decided on 2026-12-31 for
[issue #3](https://github.com/noirbizarre/console-colors/issues/3),
and the choice of a single call on the same day for
[issue #9](https://github.com/noirbizarre/console-colors/issues/9).

## Context

A user who runs a command with `--color never` or `--color always` expects help, messages, error reports and JSON
to follow that choice.
A library that detects colors cannot find out what the user chose,
and an application that uses several libraries had to pass the option to each of them
([issue #3](https://github.com/noirbizarre/console-colors/issues/3)).

A library can also have a color setting for its own output only.
A `miette-console` application can force colors for error reports with `Builder::color(true)`,
and `miette-console` must not change the choice of the whole process
([issue #9](https://github.com/noirbizarre/console-colors/issues/9)).
With `NO_COLOR` set, the library could not get ANSI sequences enabled in a Windows console for that setting.

## Decision

A `ColorChoice` is `Auto`, `Always` or `Never`.
`Always` and `Never` win over every environment variable,
because [no-color.org](https://no-color.org/) says that command-line arguments should override `NO_COLOR`.

- An application records its choice with `set_color_choice()`, and every later detection in the process follows it.
  Only the application records the choice, never a library, because a library would override the user.
  The last call wins, so that an application can apply its configuration file and then its option.
- A library passes its setting to `detect_stream_with_choice()`.
  The choice replaces the recorded one for this call only, and the recorded choice does not change
  ([pull request #10](https://github.com/noirbizarre/console-colors/pull/10)).

The choice of a call replaces the recorded one for every value, including `Auto`.
A library without a setting of its own therefore calls `detect_stream()`, which follows the recorded choice.

## Consequences

- The recorded choice is global state in the process.
- A result that an application stored before it recorded the choice does not change.
- Two incompatible versions of the crate in one application each hold their own choice.
- A library that passes `Auto` to `detect_stream_with_choice()` ignores the `Always` or `Never`
  that the application recorded.
- `detect_with()` does not read the recorded choice: its [`Context`](0005-detection-context.md) holds one.

## Alternatives considered

- Let each application apply its option itself, before it calls `console-colors`.
  A library could not find out the choice, and a library that was forgotten ignored the option
  ([issue #3](https://github.com/noirbizarre/console-colors/issues/3)).
- Record `ColorChoice::Always` from the library that needs color.
  This changes the choice for the whole process
  ([issue #9](https://github.com/noirbizarre/console-colors/issues/9)).
- Expose a function that only enables ANSI sequences for one stream
  ([issue #9](https://github.com/noirbizarre/console-colors/issues/9)).
  A detection with a choice for one call was chosen.
  Why the function was not chosen was not written down.

## Later changes and clarifications

- [Pull request #10](https://github.com/noirbizarre/console-colors/pull/10) added `detect_stream_with_choice()`.
  `detect_stream()` calls it with the recorded choice, so its behavior did not change.
- For [issue #18](https://github.com/noirbizarre/console-colors/issues/18), the documented options became
  `--color` for `Always` and `--no-color` for `Never`, instead of `--color auto|always|never`.
  The `clap` feature provides them. `ColorChoice` did not change.
  See [0008](0008-optional-clap-feature.md).
