# Usage Guide

`error-handling-review` (`errreview`) inspects Go (`.go`), Rust (`.rs`), and Kotlin (`.kt`) files for ecosystem-specific error-handling defects without executing code, reading environment variables, or making network requests.

## Commands

### `scan`

```sh
errreview scan <paths...> [--lang go|rust|kotlin|auto] [--format json|md] [--fail-on error|warn]
```

| Flag | Allowed values | Default | Description |
|---|---|---|---|
| `--lang` | `go`, `rust`, `kotlin`, `auto` | `auto` | Restrict analysis to one ecosystem or infer from file extensions |
| `--format` | `json`, `md` | `md` | Render output as deterministic JSON or Markdown |
| `--fail-on` | `error`, `warn` | `error` | Minimum severity that causes exit code `1` |

### `rules`

```sh
errreview rules [--lang go|rust|kotlin|auto] [--format json|md]
```

Lists every built-in rule (`SK018-R01` through `SK018-R15`) with its target language, default severity, description, and idiomatic fix.

## Exit codes

- `0`: Scan completed with no findings matching `--fail-on` (or `rules` command succeeded).
- `1`: One or more findings met or exceeded the `--fail-on` severity threshold.
- `2`: Usage error, unknown flag, unreadable path, or file size limit exceeded.

## Library API

Callers embedding the crate in Rust tools can invoke `run_cli`, `scan_paths`, or `scan_source` directly:

```rust
use error_handling_review::{Language, scan_source};

let findings = scan_source(
    "service.go",
    "package p\nfunc f(p string) { _ = os.Remove(p) }",
    Language::Go,
).unwrap();
assert_eq!(findings.len(), 1);
```
