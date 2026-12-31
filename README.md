<h1 align="center">console-colors</h1>

<p align="center"><strong>Universal terminal color detection for Rust.</strong></p>

<p align="center">
  <a href="https://github.com/noirbizarre/console-colors/actions/workflows/ci.yaml">
    <img src="https://github.com/noirbizarre/console-colors/actions/workflows/ci.yaml/badge.svg" alt="CI">
  </a>
  <a href="https://codecov.io/gh/noirbizarre/console-colors">
    <img src="https://codecov.io/gh/noirbizarre/console-colors/graph/badge.svg" alt="Codecov">
  </a>
  <a href="https://crates.io/crates/console-colors">
    <img src="https://img.shields.io/crates/v/console-colors" alt="crates.io">
  </a>
  <img src="https://img.shields.io/github/v/release/noirbizarre/console-colors" alt="Release">
  <img src="https://img.shields.io/github/license/noirbizarre/console-colors" alt="License">
</p>

---

A terminal application needs to know which colors the terminal can display before it writes colored output.
`console-colors` detects this from the terminal and the environment variables, so that applications behave the same way.
It has no dependencies and does not style text, so it works with any terminal library.

## Installation

```bash
cargo add console-colors
```

## Usage

```rust
use console_colors::{ColorLevel, Stream, detect_stream};

let support = detect_stream(Stream::Stderr);
if support.level() >= ColorLevel::Ansi256 {
    // Use the 256-color palette.
} else if support.has_color() {
    // Use the basic colors.
}
```

Use `detect()` for stdout.

To test how an application behaves, describe the environment instead of changing the one of the process:

```rust
use console_colors::{ColorLevel, Context, detect_with};

let context = Context::new().terminal(true).var("COLORTERM", "truecolor");
assert_eq!(detect_with(&context).level(), ColorLevel::TrueColor);
```

## Color option

An application with a `--color` option records the value once, before the first detection.
Every library that detects colors with `console-colors` then follows it.
Only the application records the choice, never a library.

```rust
use console_colors::{ColorChoice, set_color_choice};

set_color_choice(ColorChoice::Never);
assert!(!console_colors::detect().has_color());
```

The [API documentation](https://docs.rs/console-colors) shows how to convert the value of a `clap` option.

## Precedence

The first matching rule decides.
An empty variable counts as unset, including `NO_COLOR=`.

| Priority | Condition | Result |
| --- | --- | --- |
| 1 | The application recorded `Never` | No color |
| 1 | The application recorded `Always` | Detected level, or 16 colors if none is detected |
| 2 | `NO_COLOR` has any other value, including `0` and `false` | No color |
| 3 | `FORCE_COLOR` is the number `0`, or `false` | No color |
| 3 | `FORCE_COLOR` is the number `1`, `2`, or `3` or more | Exactly 16 colors, 256 colors, truecolor |
| 3 | `FORCE_COLOR` is another value | Detected level, or 16 colors if none is detected |
| 4 | `CLICOLOR_FORCE` is set to a value other than `0` | Same as the row above |
| 5 | `CLICOLOR` is `0` | No color |
| 6 | The output is not a terminal | No color, including in CI |
| 7 | Otherwise | Level detected from `TERM`, `COLORTERM`, `TERM_PROGRAM` and `CI` |

A number is a value written with digits only.
`FORCE_COLOR=false` is an extension of this crate's policy, and only the lowercase spelling disables color.

A `TERM` without color support, such as `dumb` or the monochrome DEC terminals (`vt52`, `vt320`), has no color
unless a variable or the application forces it.
The [API documentation](https://docs.rs/console-colors) describes how the level is detected.

Three choices differ from some other tools or published standards:

- `NO_COLOR` wins over `FORCE_COLOR`.
  A user who exports `NO_COLOR` can force color with `NO_COLOR= FORCE_COLOR=1 command`.
  The [CLICOLOR page](https://bixense.com/clicolors/) asks to enable color when `FORCE_COLOR` or `CLICOLOR_FORCE`
  is set, "unless `NO_COLOR` is also set".
  The example code of [force-color.org](https://force-color.org/) does the opposite.
- `FORCE_COLOR=0` and `FORCE_COLOR=false` disable color.
  [force-color.org](https://force-color.org/) says that any non-empty value forces color, regardless of the value.
- A CI job without a terminal has no color unless `FORCE_COLOR`, `CLICOLOR_FORCE` or the application forces it.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

MIT — see [LICENSE](LICENSE).
