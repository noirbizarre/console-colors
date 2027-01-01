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
It has no dependencies by default and does not style text, so it works with any terminal library.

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

## Color options

An application with a color option records the choice once, before the first detection.
Every library that detects colors with `console-colors` then follows it.
Only the application records the choice, never a library.

```rust
use console_colors::{ColorChoice, set_color_choice};

set_color_choice(ColorChoice::Never);
assert!(!console_colors::detect().has_color());
```

### `--color` and `--no-color` with `clap`

An application that uses `clap` 4 can add both options with the `clap` feature:

```bash
cargo add console-colors --features clap
```

```rust,no_run
#[derive(clap::Parser)]
struct Cli {
    #[command(flatten)]
    color: console_colors::ColorArgs,
}

let cli: Cli = console_colors::parse();
```

`parse()` replaces `Cli::parse()` and records the choice.
Help and argument errors follow the choice too, although `clap` prints them while it parses.

| Option | Choice |
| --- | --- |
| None | `ColorChoice::Auto` |
| `--color` | `ColorChoice::Always` |
| `--no-color` | `ColorChoice::Never` |

Giving both is an argument error. A user can write the options before or after a subcommand.
Without the feature, `clap` is not a dependency.

An application changes the default with `clap`, for example with `.mut_arg("color", |arg| arg.default_value("true"))`.
An application with a configuration file calls `set_color_choice()` before `parse()`,
so that help and errors follow it too.
An option that the user gives wins over both.

An application that changes the command or how it is parsed uses `clap` directly.
It gives the error to `exit_with_clap_error()`, which prints help and errors with the same colors as `parse()`:

```rust,no_run
use clap::Parser;
use console_colors::{ColorArgs, exit_with_clap_error, set_color_choice};

#[derive(Parser)]
struct Cli {
    #[command(flatten)]
    color: ColorArgs,
}

let cli = Cli::try_parse().unwrap_or_else(|error| exit_with_clap_error(error));
set_color_choice(cli.color.choice());
```

The [`clap` example](examples/clap.rs) shows the shortest code.
The [`clap_advanced` example](examples/clap_advanced.rs) changes the version and styles of the command,
and reports an error of the application.

The feature also converts `ColorChoice` from and to `clap::ColorChoice`, for an application that declares its own option:

```rust
use console_colors::set_color_choice;

let option = clap::ColorChoice::Never;
set_color_choice(option.into());
```

### Color setting of a library

A library with a color setting for its own output passes it for one call, without changing the recorded choice:

```rust
use console_colors::{ColorChoice, Stream, detect_stream_with_choice};

let support = detect_stream_with_choice(Stream::Stderr, ColorChoice::Always);
assert!(support.has_color());
```

The choice of the call replaces the recorded one, so a library without a setting calls `detect_stream()`.

## Windows consoles

`detect()`, `detect_stream()` and `detect_stream_with_choice()` enable ANSI sequences
in the Windows console of the stream they check, when the result has color.
An application needs no separate step, and the detection can therefore change the console mode.

`detect_with()` never changes a console.
The [API documentation](https://docs.rs/console-colors) describes what happens when a console refuses the mode.

## Use with `console`

[`console`](https://docs.rs/console) reads the environment itself, so an application gives it the detected result.
Set each stream at the start of the application.
Crates that use the default `console` styles then follow the same result.

```rust
use console_colors::{ColorLevel, Stream, detect_stream};

let stdout = detect_stream(Stream::Stdout);
let stderr = detect_stream(Stream::Stderr);
console::set_colors_enabled(stdout.has_color());
console::set_colors_enabled_stderr(stderr.has_color());
console::set_true_colors_enabled(stdout.level() == ColorLevel::TrueColor);
console::set_true_colors_enabled_stderr(stderr.level() == ColorLevel::TrueColor);
```

`console` writes an RGB or 256-color style even when the output cannot display it,
so the application chooses its colors from `level()`.
The [`console` example](examples/console.rs) also shows:

- how to choose a color for each level;
- how to keep redirected JSON free of color, even with `--color`;
- how to color stderr in GitHub Actions logs, which have no terminal.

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
| 7 | Otherwise | Level detected from `TERM`, `COLORTERM`, `TERM_PROGRAM`, `CLICOLOR`, `CI` and whether the system is Windows |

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
The [Architecture Decision Records](docs/adr/README.md) explain why the crate is designed this way.

## License

MIT — see [LICENSE](LICENSE).
