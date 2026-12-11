# tempest-amber

![CI](https://img.shields.io/github/actions/workflow/status/SpicedRumba/tempest-amber/ci.yml?branch=main&label=CI) ![Rust](https://img.shields.io/badge/rust-1.70+-DEA584) ![License](https://img.shields.io/github/license/SpicedRumba/tempest-amber?color=blue) ![Version](https://img.shields.io/badge/version-1.11.8-green)

tempest-amber is a Rust command-line tool for high-throughput text transformation. It reads files, trims whitespace, adds line numbers, and writes formatted output. Powered by Clap for argument parsing, Rayon for parallelism, and Serde for structured config. Includes unit tests and assert_cmd integration tests.

## Features

- Clap derive macros for ergonomic CLI arguments (--input, --output, --verbose)
- Stdin support: `cat file.txt | tempest-amber --output -`
- Integration tests with assert_cmd and predicates
- Rayon-powered parallel line processing for large files
- 100% safe Rust -- no unsafe blocks
- Serde Serialize/Deserialize for structured configuration (Config struct)

## Prerequisites

- Rust 1.70 or higher (stable toolchain)
- Cargo (included with Rust)

## Installation

```bash
cargo install tempest_amber
# or from source
git clone https://github.com/SpicedRumba/tempest-amber.git
cd tempest-amber && cargo build --release
```

## Usage

```bash
# Process a file with default settings
tempest_amber --input file.txt --output result.txt

# With verbose output and line numbering
tempest_amber -v --input file.txt
# => Processed 42 lines
# => Done in 1.23ms

# Process from stdin
cat file.txt | tempest_amber --output -
```

## Project Structure

```
tempest-amber/
├── src/main.rs
├── tests/integration_test.rs
├── Cargo.toml
├── README.md  LICENSE  CHANGELOG.md  CONTRIBUTING.md  CODE_OF_CONDUCT.md
├── .github/
│   ├── workflows/ci.yml
│   ├── ISSUE_TEMPLATE/
│   │   ├── bug_report.md
│   │   └── feature_request.md
│   └── PULL_REQUEST_TEMPLATE.md
└── .gitignore
```

## Running Tests

```bash
cargo test
# with output
cargo test -- --nocapture
```

## Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) for detailed guidelines.

Quick start:

1. Fork the repository
2. Create a feature branch: `git checkout -b feature/my-feature`
3. Make your changes and run tests (see [Running Tests](#running-tests) above)
4. Commit with a clear message: `git commit -am 'Add: my feature'`
5. Push to your fork: `git push origin feature/my-feature`
6. Open a Pull Request

Please ensure all tests pass before submitting a pull request.

## Changelog

See [CHANGELOG.md](CHANGELOG.md) for a list of changes and version history.

## License

This project is licensed under the Apache-2.0 -- see the [LICENSE](LICENSE) file for details.

Copyright (c) 2026 raj dubois.
