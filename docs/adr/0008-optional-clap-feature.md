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

`clap` prints help and argument errors while it parses, before an application can read the options.
Two functions make them follow the choice of the user:

- `parse()` replaces `Parser::parse()` and records the choice. It is for an application that does not change the command.
- `exit_with_clap_error()` prints an error that `clap` returned.
  An application can therefore change the command, or parse it in any way that `clap` offers.

The feature also converts `ColorChoice` from and to `clap::ColorChoice`,
so that an application with its own option does not write the conversion.

`clap` is the only optional dependency.
The feature enables the `std` feature of `clap`, which `clap` requires,
and its `color` feature, without which `clap` does not give the text of an error with its styles.
`ColorArgs` implements the `clap` traits without the derive macros, so the feature does not add them.

## Consequences

- A project that does not enable the feature does not compile `clap`.
- An application that disabled the `color` feature of `clap` gets it again when it enables the `clap` feature.
- The public API of the feature contains types of `clap` 4.
  Accepting `clap` 5 will be a breaking change for the projects that enable the feature.
- The `no-runtime-dependencies` hook in [`prek.toml`](../../prek.toml) fails when the crate has a dependency by default,
  or any dependency other than `clap` with every feature enabled.
- The crate is its own development dependency, to enable the feature for the tests and examples.
  The minimum Rust version job in CI checks the crate without the feature.
- Another optional dependency has to replace this decision.

## Alternatives considered

- Only show the declaration in the documentation and the examples.
  Each application then copies the flags, the check for conflicts and the code that colors help and errors.
- Only provide `parse()`. An application that changes its command could not use it.
- Publish a separate crate for the `clap` integration. This was not discussed.
