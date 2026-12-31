# 0005. Describe the inputs of a detection with a `Context`

## Status

Accepted. Decided on 2026-12-31, with the
[first implementation](https://github.com/noirbizarre/console-colors/commit/d620cd6f46aaa19e4a521e553d74bd29257b8bcc).

## Context

The result of a detection depends on environment variables, the operating system and whether the output is a terminal.
These belong to the process and the machine,
so a developer cannot test how an application behaves without controlling them.
An application can also write to an output other than stdout and stderr.

## Decision

A `Context` holds the inputs of a detection, and `detect_with()` computes the result from it alone.

- `Context::new()` is empty and reads nothing from the process,
  so the same calls give the same result on every machine.
- `Context::from_env()` reads the current process.
  It copies only the variables that detection reads, so that a `Context` never holds unrelated secrets.
  The caller says whether the output is a terminal, because only the caller knows which output it writes to.
- `detect()` and `detect_stream()` build a `Context` from the process, and apply the same rules.

## Consequences

- Tests of the precedence rules do not change the environment of the process.
- Every new input of detection has to be added to `Context`.
- `detect_with()` and stream detection can differ on Windows,
  because only stream detection can [find that a console refuses ANSI sequences](0004-windows-console-ansi-activation.md).

## Alternatives considered

No alternative was written down.

## Later changes and clarifications

- `Context` gained a color choice for [issue #3](https://github.com/noirbizarre/console-colors/issues/3).
  `Context::from_env()` copies the recorded choice, and `Context::new()` uses `Auto`.
  See [0003](0003-color-choice.md).
- [Pull request #6](https://github.com/noirbizarre/console-colors/pull/6) set the boundary with the console:
  `detect_with()` never changes it.
