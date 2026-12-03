# Architecture

## Overview

`trysac-error-handling-review` (`error_handling_review`) is a zero-dependency, deterministic static analyser written in Rust (edition 2024). It reviews Go, Rust, and Kotlin source files for 15 ecosystem-specific error-handling anti-patterns (`SK018-R01` through `SK018-R15`).

## Module Layout

- `src/lib.rs`: Public domain types (`Language`, `LanguageFilter`, `Severity`, `Format`, `Finding`, `ScanReport`, `Error`, `Command`, `CliResponse`), bounded filesystem traversal (`MAX_SOURCE_BYTES`, `MAX_DIRECTORY_DEPTH`, `MAX_SCANNED_FILES`), deterministic JSON/Markdown rendering, and CLI argument parsing (`parse_args`, `run_cli`).
- `src/rules.rs`: Static rule catalog (`RuleId`, `RuleDefinition`, `all_rules`, `rules_for_language`) and single-pass line/context scanners for Go (`R01`..`R06`), Rust (`R07`..`R11`), and Kotlin (`R12`..`R15`).
- `skill/error-handling-review/`: Standalone Lite skill with `SKILL.md`, per-language checklists, and a POSIX `sh`/`awk` scanner covering `R01`, `R03`, `R07`, and `R12`.
- `pro/error-handling-review/`: Full Pro skill pack covering all 15 rules with decision trees, before/after examples, test cases, agent flows, report template, and POSIX `sh`/`awk` scanner.

## Determinism and Safety Guarantees

1. Every directory read and finding list is sorted lexicographically before inspection and before rendering.
2. Every file read checks `MAX_SOURCE_BYTES` (2 MiB) prior to allocation.
3. No network calls, environment reads, or sub-process executions exist in the library.
