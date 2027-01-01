# 0002. Have no runtime dependencies

## Status

Superseded by [0008](0008-optional-clap-feature.md). Decided on 2026-12-31, with the
[first implementation](https://github.com/noirbizarre/console-colors/commit/d620cd6f46aaa19e4a521e553d74bd29257b8bcc).

## Context

Applications and libraries add `console-colors` to detect colors.
Each dependency of the crate would also become a dependency of the projects that use it.

## Decision

The crate has no normal dependencies and no build dependencies, for any target or feature.
The crate is then easier to integrate into any project,
and does not impose a dependency tree on the projects that use it.

Development dependencies are allowed, for the examples, the documentation tests and the Windows test.

This reason was written down after the decision, in the work on
[issue #13](https://github.com/noirbizarre/console-colors/issues/13).

## Consequences

- Features that a crate could provide are written in `console-colors`, and maintained there.
  For example, the crate declares the two Windows functions that it calls,
  which needs [`unsafe` code](../../src/windows.rs).
- A proposal that needs a dependency, such as one that comes out of the
  [terminfo investigation](https://github.com/noirbizarre/console-colors/issues/12),
  has to replace this decision.
- The `no-runtime-dependencies` hook in [`prek.toml`](../../prek.toml) fails when `cargo tree` lists
  a normal or build dependency. It runs when `Cargo.toml` changes.

## Alternatives considered

- Depend on `windows-sys` for Windows only, so that other systems keep a crate without dependencies.
  [Issue #5](https://github.com/noirbizarre/console-colors/issues/5) allowed it.
  [Pull request #6](https://github.com/noirbizarre/console-colors/pull/6) declared the two functions in the crate
  instead, so that the crate keeps no runtime dependency on any system.

## Later changes and clarifications

- The hook was added after the decision, by
  [pull request #7](https://github.com/noirbizarre/console-colors/pull/7).
  No check rejected a runtime dependency before.
