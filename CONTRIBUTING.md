# Contributing to toml-diff

Thank you for contributing to `toml-diff`!

## Development Setup

1. Install Rust (1.70+): https://rustup.rs/
2. Clone the repository:
   ```bash
   git clone https://github.com/html-sy/toml-diff.git
   cd toml-diff
   ```
3. Run Clippy and the test suite:
   ```bash
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```

## Guidelines

- Keep `toml-diff` **zero-dependency** to preserve fast builds and minimal supply-chain risk.
- Add unit and integration tests for parser edge cases, diff rules, or CLI options.
