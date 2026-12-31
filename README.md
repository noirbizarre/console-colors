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
`console-colors` is a Rust library for this detection.
The detection API is not written yet.

## Installation

```bash
cargo add console-colors
```

## Usage

```rust
console_colors::run()?;
```

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

MIT — see [LICENSE](LICENSE).
