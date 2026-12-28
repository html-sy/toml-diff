# toml-diff

[![CI](https://github.com/html-sy/toml-diff/actions/workflows/ci.yml/badge.svg)](https://github.com/html-sy/toml-diff/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

A fast, **zero-dependency** semantic diff tool for **TOML** and **JSON** configuration files written in Rust.

Unlike line-based `diff`, `toml-diff` parses both files structurally so formatting changes, comments, and reordered keys never create noisy diffs—making it ideal for reviewing `Cargo.toml`, `pyproject.toml`, `package.json`, and CI configuration drift.

## Features

- **Zero external dependencies** — fast compilation, tiny binary, minimal supply-chain footprint.
- **Semantic comparison** — ignores comments, whitespace, and key ordering in tables and objects.
- **TOML + JSON support** — auto-detects format by file extension (or override with `--input toml|json`).
- **Path filtering & array ordering** — ignore noisy keys with `--ignore <path>` and optionally compare arrays as unordered sets with `--ignore-array-order`.
- **CI/CD friendly** — supports `text`, `json`, and `github` (GitHub Actions annotations) output formats plus `--exit-code` (`1` when differences exist).
- **Library + CLI** — use from the terminal or embed `toml_diff` in your own Rust projects.

## Installation

```bash
cargo install --git https://github.com/html-sy/toml-diff
```

Or build from source:

```bash
git clone https://github.com/html-sy/toml-diff.git
cd toml-diff
cargo build --release
```

## Quick Start

Compare two TOML files:

```bash
toml-diff examples/old.toml examples/new.toml
```

Example output:

```text
- dependencies.anyhow = "1.0"
~ dependencies.serde.version: "1.0.190" -> "1.0.200"
+ dependencies.serde.features[1] = "rc"
+ dependencies.thiserror = "2.0"
~ package.version: "0.1.0" -> "0.2.0"

5 difference(s) found.
```

Ignore specific paths and fail CI if other changes exist:

```bash
toml-diff --ignore package.version --exit-code old.toml new.toml
```

Output JSON or GitHub Actions annotations:

```bash
toml-diff --format json old.toml new.toml
toml-diff --format github old.toml new.toml
```

## Library Usage

```rust
use toml_diff::{diff_values, parse_config, DiffOptions, InputFormat};

let old = parse_config("a.toml", "port = 8080\nhost = \"localhost\"\n", InputFormat::Toml).unwrap();
let new = parse_config("b.toml", "host = \"localhost\"\nport = 9090\n", InputFormat::Toml).unwrap();

let diffs = diff_values(&old, &new, &DiffOptions::default());
assert_eq!(diffs.len(), 1);
assert_eq!(diffs[0].path(), "port");
```

## Contributing

Contributions are welcome! See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

## License

MIT — see [LICENSE](LICENSE) for details.
