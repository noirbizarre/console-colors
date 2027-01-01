# AGENTS.md

Notes for anyone — human or otherwise — changing this repository.

## What this project is

Universal terminal color detection for Rust.

The library resolves how many colors an output can display.
It does not style text or write escape sequences.
The only thing it changes is the mode of a Windows console, so that the colors it reports can be displayed.

## Non-negotiable invariants

Each of these should be enforced by a hook or a test. An invariant nothing
checks is a comment, and it will be violated.

1. **`NO_COLOR` wins over every other variable, and only the user's `ColorChoice` wins over it** — enforced by
   `src/detect/tests.rs`.
2. **A redirected output has no color unless a variable or the `ColorChoice` forces it** — enforced by
   `src/detect/tests.rs`.
3. **Tests never depend on the process environment**: they build a `Context`, record a choice that overrides it,
   or set every variable themselves in a test binary of their own.
   The last check of `tests/choice.rs` is the exception: it reads the environment
   to compare `detect()` with `detect_with()`, and expects no specific color level.
4. **No runtime dependencies by default, and only `clap` as an optional one** — enforced by
   the `no-runtime-dependencies` hook in `prek.toml`.
   Development dependencies only serve the examples, the documentation tests
   and the Windows test.
5. **In the library, `unsafe` code stays in `src/windows.rs`** — enforced by the lint attributes in `lib.rs`.
   `tests/windows.rs` also uses `unsafe` code, to create consoles and change the environment.

A change to the precedence rules updates the crate documentation in `lib.rs`, the README and the tests together.

## Layout

```text
src/
├── lib.rs          the public API and the precedence documentation
├── args.rs         the `clap` feature: ColorArgs, parsing and the ColorChoice conversions
├── color.rs        ColorLevel, ColorSupport and Source
├── choice.rs       ColorChoice and the choice recorded for the process
├── context.rs      the environment and terminal inputs
├── detect.rs       the precedence policy
├── windows.rs      the activation of ANSI sequences in Windows consoles
├── args/tests.rs   the tests of the parsing internals
└── detect/tests.rs the detection tests
tests/
├── args.rs         the `clap` feature
├── choice.rs       the choice recorded for the process
└── windows.rs      the activation in real Windows consoles
examples/
├── clap.rs         the color options of `clap` with the least code
├── clap_advanced.rs  the color options with a customized `clap` command
└── console.rs      the detected result applied to `console`
docs/adr/           the Architecture Decision Records
```

There is no binary. Anything `pub` in `lib.rs` is public API, so keep the
surface small and deliberate.

## Style

**Every non-obvious line carries a comment saying why.** Not what — the code
says what. Ideally naming the failure it prevents. A comment that restates the
code is worse than none.

**Detection cannot fail.** An unknown value falls through to a documented rule instead of returning an error.

**Test names are sentences.** `an_unchanged_input_produces_no_output`, not
`test_run_2`. The name should say what would be broken if it failed.

## Commits

Conventional Commits, enforced by Commitizen with Emotional on `commit-msg`. The type becomes a
changelog heading, so choose it as if someone will read it in release notes —
because they will.

## Releases

Driven by gh-ship. Never bump a version or push a tag by hand: `cliff.toml`
derives the version from the commit history, `prepare-release` applies it, and
`.github/ship.yml` is the contract between them. See CONTRIBUTING.md.

## Before you push

Follow [CONTRIBUTING.md's validation guidance](CONTRIBUTING.md#before-you-push)
to choose checks relevant to the change and report any skipped checks in your
handoff or PR description.

## This repository is generated from a template

The toolchain, hooks, CI and release workflows come from
[rust.tpl](https://github.com/noirbizarre/rust.tpl). `mise tpl:update` fetches the
latest render and `mise tpl:merge` applies it. Files carrying template-owned content end with
project-specific section markers: add below them. Global mise tools instead go
between the begin/end project-specific tools markers inside `[tools]`.

Changing template-owned content here fixes it in one repository. Changing it in
the template fixes it in all of them — prefer that.
