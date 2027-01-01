# Changelog

All notable changes to this project will be documented in this file.

This project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.3.0](https://github.com/noirbizarre/console-colors/compare/0.2.1..0.3.0) - 2027-01-01

### 💫 Features

- Provide the --color and --no-color options for clap ([#19](https://github.com/noirbizarre/console-colors/issues/19)) - ([85fb328](https://github.com/noirbizarre/console-colors/commit/85fb32854355cc938af8e69f52f03bf4bf0286e5))

## [0.2.1](https://github.com/noirbizarre/console-colors/compare/0.2.0..0.2.1) - 2026-12-31

### 🐛 Bug Fixes

- Detect the colors of more terminal names - ([985db4a](https://github.com/noirbizarre/console-colors/commit/985db4a7b5eca87adde52227ba791b9c1e8bc98a))

### 📚 Documentation

- Record the decisions on terminfo and terminal queries - ([492b2e1](https://github.com/noirbizarre/console-colors/commit/492b2e11e4c9433650785eae7252bb7e32ef58df))
- Record the architecture decisions in ADRs ([#15](https://github.com/noirbizarre/console-colors/issues/15)) - ([3c0b120](https://github.com/noirbizarre/console-colors/commit/3c0b120b5681eb5612078c3c3e7bb86a2dbfaa7d))

## [0.2.0](https://github.com/noirbizarre/console-colors/compare/0.1.0..0.2.0) - 2026-12-31

### 💫 Features

- Detect a stream with a choice for one call ([#10](https://github.com/noirbizarre/console-colors/issues/10)) - ([496f4c2](https://github.com/noirbizarre/console-colors/commit/496f4c277e9a2d2e266fdc38523c70af87105cc6))

## 0.1.0 - 2026-12-31

### 💫 Features

- Enable ANSI colors in Windows consoles ([#6](https://github.com/noirbizarre/console-colors/issues/6)) - ([e627209](https://github.com/noirbizarre/console-colors/commit/e62720909ccbe3164b1ff5ed680763da020b8e7f))
- Apply a recorded color choice to every detection - ([111a32f](https://github.com/noirbizarre/console-colors/commit/111a32fd6e9403f4eb0c07837eba01366b07a999))
- Detect terminal color support - ([d620cd6](https://github.com/noirbizarre/console-colors/commit/d620cd6f46aaa19e4a521e553d74bd29257b8bcc))

### 🐛 Bug Fixes

- Report no color for monochrome DEC terminals - ([e4f02db](https://github.com/noirbizarre/console-colors/commit/e4f02db30ce0f07ef1447e0f90044bd387c46471))

### 📚 Documentation

- Add the tests and examples to the layout - ([3e03268](https://github.com/noirbizarre/console-colors/commit/3e03268fd0d868ffc78c8e1bdb16f17b4e41a821))
- Describe every use of the development dependencies - ([3aa0b6f](https://github.com/noirbizarre/console-colors/commit/3aa0b6fbeb7df0176676fec5877c05b598df6c04))
- Clarify where unsafe code is allowed - ([adc7218](https://github.com/noirbizarre/console-colors/commit/adc7218ceeace0214422683d2e4ac81fa9ddddf7))
- Document the console activation in detect - ([4826d5f](https://github.com/noirbizarre/console-colors/commit/4826d5f83a34d219bad724ffd231e922105e7f73))
- Mention the color choice for CI jobs - ([e0ef5f8](https://github.com/noirbizarre/console-colors/commit/e0ef5f89fe84cb47ebf6b6917f4e3ce68404d013))
- List every input of the detected level - ([711b588](https://github.com/noirbizarre/console-colors/commit/711b58846a7501299fa3a1a85f40f56c7300346a))
- Explain how to use the result with console and clap - ([859c61b](https://github.com/noirbizarre/console-colors/commit/859c61bf2c598df23853201567ff785a413608dc))

### 🧪 Tests

- Accept a console that refuses ANSI sequences - ([c0b6439](https://github.com/noirbizarre/console-colors/commit/c0b6439e89e33936be170a94fb375af7956b9f8b))

### 🏗️ Build

- Reject runtime dependencies in a hook - ([387768e](https://github.com/noirbizarre/console-colors/commit/387768e67f0979c984b65838632ec727ad1fee39))

### 🧹 Chores

- Update the project template - ([b3da2ea](https://github.com/noirbizarre/console-colors/commit/b3da2ea1ec4bdc187bb235edc17d8c478c2b3983))
- Add the README introduction and tool lockfile - ([5273aae](https://github.com/noirbizarre/console-colors/commit/5273aae6d9da96a898882421403bc07c291e247c))

### Tpl

- Render rust at main - ([c960161](https://github.com/noirbizarre/console-colors/commit/c9601613b1be0327b2ab2632f8704d2ecb74a2e6))
- Render rust at main - ([1843982](https://github.com/noirbizarre/console-colors/commit/1843982912bf2cd9368042f402043507d9a5eefd))

## ❤️ New Contributors

* @noirbizarre made their first contribution in [#8](https://github.com/noirbizarre/console-colors/pull/8)
