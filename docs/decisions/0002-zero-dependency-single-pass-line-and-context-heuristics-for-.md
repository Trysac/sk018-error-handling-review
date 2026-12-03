# Zero-dependency single-pass line and context heuristics for multi-language error handling review

Status: accepted (generated, pending human review)

## Context

SK018 requires a deterministic, offline static analyser in Rust and companion POSIX sh/awk scripts that detect 15 concrete error-handling anti-patterns across Go (SK018-R01..R06), Rust (SK018-R07..R11), and Kotlin (SK018-R12..R15) without external parser dependencies, network calls, or environment variable reads.

## Decision

Implement the analyser using the Rust standard library only, combining comment-stripping, scope tracking (package main, #[cfg(test)], @Test, and coroutine context), and short sliding windows for multi-line rules (Go log-and-return R05 and Kotlin catch/runCatching blocks R12..R14), with lexicographically sorted file traversal and findings.

## Consequences

Analysis runs deterministically in sub-millisecond time with zero external crates, enforces strict size and depth bounds on untrusted inputs, and keeps the CLI and Lite/Pro shell scripts aligned.
