# error-handling-review

Deterministic static analysis of error handling in Go, Rust, and Kotlin. It identifies common anti-patterns like discarded errors, incorrect wrapping, and unsafe unwrap calls to improve system reliability.

## Install

Build from source using Cargo:

```sh
cargo build --release
```

## Usage

Use the CLI to scan source files:

```rust
use error_handling_review::{Format, run_cli};

let response = run_cli(&[
    "errreview", "scan", "tests/fixtures/go_r01_positive.go", "--format", "md",
]);
assert_eq!(response.exit_code, 1);
assert!(response.output.contains("SK018-R01"));
assert_eq!(Format::Markdown.as_str(), "md");
```

## Exit codes

| Code | Meaning |
|---|---|
| `0` | No findings matching the failure threshold |
| `1` | One or more findings met the configured failure threshold |
| `2` | Usage error, invalid flags, or unreadable input path |

See [docs/SECURITY.md](docs/SECURITY.md) for threat model and limitations.