# Project record

## Objective

Review error handling in Go (errors.Is/As, wrapping), Rust (Result, thiserror, anyhow, unwrap) and Kotlin (Result, exceptions, coroutines). This tool provides static analysis to identify common anti-patterns and suggest idiomatic remediations.

## Scope

- Static analysis of Go, Rust, and Kotlin source code for 15 predefined error-handling rules (SK018-R01 to SK018-R15).
- CLI for scanning paths, generating reports in JSON or Markdown, and querying rule definitions.
- Deterministic reporting and analysis without external dependencies.

## Out-of-scope

- Full flow analysis, inter-procedural analysis, or taint tracking.
- Support for Java, C#, or languages outside the specified Go/Rust/Kotlin set.
- Automatic remediation or refactoring (the tool only suggests fixes).
- Execution of build scripts, compilers, or analyzing compiled artifacts.

## Effort metrics

| Metric | Value |
|---|---|
| Tokens (input / output) | 2926320 / 47774 |
| Hours (human) | pending measurement |
| Cost (USD) | 1.4710 |

## Factory run sk018 (measured from API usage)

| Date (UTC) | Phase | Model | Batch | Input | Output | Cache write | Cache read | Cost (USD) |
|---|---|---|---|---|---|---|---|---|
| 2026-12-03 | generation | google/gemini-4-argon | yes | 6886 | 35480 | 0 | 0 | 0.7371 |
| 2026-12-03 | fix-1 | google/gemini-3.8-flash | no | 107312 | 2243 | 0 | 402391 | 0.1191 |
| 2026-12-03 | fix-2 | google/gemini-3.8-flash | no | 126639 | 3607 | 0 | 463975 | 0.1433 |
| 2026-12-03 | fix-3 | google/gemini-3.8-flash | no | 153673 | 1835 | 0 | 654293 | 0.1712 |
| 2026-12-03 | fix-4 | google/gemini-3.8-flash | no | 141814 | 2708 | 0 | 142945 | 0.1272 |
| 2026-12-03 | audit | google/gemini-3.8-flash | no | 162297 | 754 | 0 | 538528 | 0.1649 |
| 2026-12-03 | docs | google/gemini-3.1-flash-lite | no | 25567 | 1147 | 0 | 0 | 0.0081 |

Total: $1.4710. Prices: vertex line, as measured by its adapter. Providers serve the current version of each model id, so the date tells which version answered; versions, launch stages and price sources per line are in the factory's model register (docs/MODELS.md).
