---
name: error-handling-review
description: "Review error handling in Go (errors.Is/As, wrapping), Rust (Result, thiserror, anyhow, unwrap) and Kotlin (Result, exceptions, coroutines). Use when reviewing or writing error paths, or removing panics."
metadata:
  version: "1.0.0"
---

# Error Handling Review (Lite)

Review Go, Rust, and Kotlin source files to eliminate swallowed errors, broken error chains, unguarded panics, and silent exception handlers.

## When to Use

- The user asks to review error handling in Go, Rust, or Kotlin.
- The user asks whether to use `errors.Is` / `errors.As` vs `==` or type assertions in Go.
- The user wants to remove `.unwrap()` / `.expect()` in Rust or choose between `thiserror` and `anyhow`.
- The user wants to audit `catch` blocks, `runCatching`, or coroutines cancellation in Kotlin.

## When NOT to use

- Retries, timeouts and fallbacks across service boundaries: use resilience-review.
- Languages other than Go, Rust and Kotlin: the rules target those three.
- Deadlocks or goroutine leaks hidden behind error paths: use concurrency-review.
- Personal data leaking through error messages or logs: use pii-in-logs-review.
- Production incidents already happening: follow an incident runbook such as llm-incident-runbook or sre-runbooks-slo, then review the code.

## Agent Flow

1. Detect the target language (`.go`, `.rs`, `.kt`) and whether the target is a reusable library or an application binary.
2. Run the standalone POSIX script `sh skill/error-handling-review/scripts/scan.sh <paths...>` (or `errreview scan <paths...>` when the CLI is available).
3. For each finding, verify whether it is a genuine defect or an intentional boundary decision.
4. Apply the idiomatic fix from `references/checklists.md`.
5. Add or update unit tests covering the error path.
6. Re-run the scan to confirm zero remaining findings.
7. Emit a concise severity-grouped summary.

## Running the Lite Script without Building the CLI

```sh
sh skill/error-handling-review/scripts/scan.sh path/to/src
```

- Prints findings as `file:line: RULE message`.
-Covers Lite rules: `SK018-R01` (Go blank `_` discard), `SK018-R03` (Go `err == ErrX`), `SK018-R07` (Rust `unwrap`/`expect` outside tests), and `SK018-R12` (Kotlin empty/log-only `catch`).
- Exit codes: `0` no findings, `1` findings detected, `2` usage or path error.
