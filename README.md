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

## Environment variables

The first matching rule decides, and an empty variable counts as unset.

| Priority | Condition | Result |
| --- | --- | --- |
| 1 | `NO_COLOR` is set | No color |
| 2 | `FORCE_COLOR` is `0` or `false` | No color |
| 2 | `FORCE_COLOR` is `1`, `2`, `3` or more | 16 colors, 256 colors, truecolor |
| 2 | `FORCE_COLOR` is another value | Color forced at the detected level, at least 16 colors |
| 3 | `CLICOLOR_FORCE` is not `0` | Color forced at the detected level, at least 16 colors |
| 4 | `CLICOLOR` is `0` | No color |
| 5 | The output is not a terminal | No color, including in CI |
| 6 | Otherwise | Level detected from `TERM`, `COLORTERM`, `TERM_PROGRAM` and `CI` |

The [API documentation](https://docs.rs/console-colors) describes how the level is detected.

Two choices differ from some other tools:

- `NO_COLOR` wins over `FORCE_COLOR`.
  A user who exports `NO_COLOR` can force color with `NO_COLOR= FORCE_COLOR=1 command`.
- A CI job without a terminal has no color unless `FORCE_COLOR` or `CLICOLOR_FORCE` is set.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

MIT — see [LICENSE](LICENSE).
