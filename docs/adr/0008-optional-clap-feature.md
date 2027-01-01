# 0008. Have no dependencies by default, and accept `clap` as an optional one

## Status

Accepted. Decided on 2027-01-01 for [issue #18](https://github.com/noirbizarre/console-colors/issues/18).
Replaces [0002](0002-no-runtime-dependencies.md).

## Context

[Issue #18](https://github.com/noirbizarre/console-colors/issues/18) asks for `--color` and `--no-color`
instead of `--color auto|always|never`.
The crate only showed how to declare the option, so each application copied the declaration and its conversion
to a `ColorChoice`.

Two flags need more code than one option with a value, because giving both has to be an error.
`clap` checks conflicts for each command before it shares global options with subcommands,
so it accepts `app --color check --no-color`.

[0002](0002-no-runtime-dependencies.md) allowed no dependency for any feature,
so that the crate does not impose a dependency tree on the projects that use it.

## Decision

The crate has no normal or build dependencies by default, for any target.

The `clap` feature, which is not enabled by default, adds `clap` and the `ColorArgs` type.
`ColorArgs` declares both flags, rejects their simultaneous use and returns a `ColorChoice`.
It does not record the choice, because [only the application does](0003-color-choice.md).
The feature also converts `ColorChoice` from and to `clap::ColorChoice`,
so that an application with its own option does not write the conversion.

`clap` is the only optional dependency.
The feature enables only the `std` feature of `clap`, which `clap` requires.
`ColorArgs` implements the `clap` traits without the derive macros, so the feature does not add them.

## Consequences

- A project that does not enable the feature does not compile `clap`.
- The public API of the feature contains types of `clap` 4.
  Accepting `clap` 5 will be a breaking change for the projects that enable the feature.
- The `no-runtime-dependencies` hook in [`prek.toml`](../../prek.toml) fails when the crate has a dependency by default,
  or any dependency other than `clap` with every feature enabled.
- The crate is its own development dependency, to enable the feature for the tests and examples.
  The minimum Rust version job in CI checks the crate without the feature.
- Another optional dependency has to replace this decision.

## Alternatives considered

- Only show the declaration in the documentation and the examples.
  Each application then copies the flags and the check for conflicts.
- Publish a separate crate for the `clap` integration. This was not discussed.
