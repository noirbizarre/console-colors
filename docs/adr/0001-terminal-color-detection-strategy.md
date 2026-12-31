# 0001. Detect colors from the environment, in a fixed order of precedence

## Status

Accepted. Decided on 2026-12-31, with the
[first implementation](https://github.com/noirbizarre/console-colors/commit/d620cd6f46aaa19e4a521e553d74bd29257b8bcc).

## Context

A terminal application needs to know which colors it can display before it writes colored output,
and applications should [behave the same way](../../README.md).
Users and CI jobs set variables such as `NO_COLOR`, `FORCE_COLOR` and `CLICOLOR_FORCE`,
and the published conventions for them do not agree with each other.

## Decision

Detection reads environment variables, the operating system and whether the output is a terminal.
It does not query the terminal.

The first matching rule decides:

1. `NO_COLOR`, so that a user who asked for no color never receives escape codes.
2. `FORCE_COLOR`, then `CLICOLOR_FORCE`, which force color even when the output is redirected.
3. `CLICOLOR=0`, which disables color.
4. An output that is not a terminal has no color, including in CI,
   so that `command > file` in a CI job does not write escape codes to the file.
5. Otherwise, the level comes from hints about the terminal:
   - a `TERM` without color comes first, because other variables can be inherited from a terminal
     that is no longer the output;
   - `TERM_PROGRAM` comes before the `256color` suffix of `TERM`,
     because terminal applications often announce `xterm-256color`.

An empty variable counts as unset, and a value that detection does not know falls through to a later rule,
so detection cannot fail.
The [API documentation](../../src/lib.rs) lists every value of each rule.

## Consequences

- A user who exports `NO_COLOR` must clear it to force color, with `NO_COLOR= FORCE_COLOR=1 command`.
  The [CLICOLOR page](https://bixense.com/clicolors/) gives `NO_COLOR` the same priority,
  and the example code of [force-color.org](https://force-color.org/) does the opposite.
- `FORCE_COLOR=0` and `FORCE_COLOR=false` disable color,
  although [force-color.org](https://force-color.org/) says that any non-empty value forces color.
- A CI job that displays colored logs without a terminal has to force color.
- A terminal that the rules do not describe can get a level that differs from what it can display.
  A `TERM` with an unlisted name gets 16 colors.

## Alternatives considered

- Query the terminal. No decision has been taken on whether detection should do it.
  [Issue #14](https://github.com/noirbizarre/console-colors/issues/14) is open to investigate it.
- Read terminfo. No decision has been taken.
  [Issue #12](https://github.com/noirbizarre/console-colors/issues/12) is open to investigate it.

## Later changes and clarifications

- The first implementation treated `TERM` values that start with `vt1` or `vt2` as having no color.
  [Commit e4f02db](https://github.com/noirbizarre/console-colors/commit/e4f02db30ce0f07ef1447e0f90044bd387c46471)
  extended this to every DEC terminal, except `vt100+`, `vt525` and `vt525-w`, which terminfo gives colors.
  terminfo was the reference for this rule, and detection does not read it.
- The same commit, for [issue #2](https://github.com/noirbizarre/console-colors/issues/2),
  documented the empty variables and the differences from the published conventions.
- The [color choice](0003-color-choice.md) of the user was later placed before every variable.
- The two alternatives left open were later rejected: detection does not [read terminfo](0006-no-terminfo.md)
  and does not [query the terminal](0007-no-terminal-query.md).
