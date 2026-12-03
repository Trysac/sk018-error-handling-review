# Error Handling Checklists (Go, Rust, Kotlin)

## Go Checklist

- **SK018-R01 (No discarded errors)**: Never assign `_ = call()` on functions returning an `error`. Check `if err != nil` and return or handle.
- **SK018-R02 (Wrap with `%w`)**: Use `fmt.Errorf("context: %w", err)` instead of `%v` or `%s` so callers can inspect the chain.
- **SK018-R03 (Use `errors.Is`)**: Replace `if err == io.EOF` with `if errors.Is(err, io.EOF)`.
- **SK018-R04 (Use `errors.As`)**: Replace `pe, ok := err.(*PathError)` with `var pe *PathError; if errors.As(err, &pe)`.

## Rust Checklist

- **SK018-R07 (No `unwrap`/`expect` in production)**: Propagate errors with `?` or handle with pattern matching; keep `.unwrap()` inside `#[cfg(test)]` or `tests/`.
- **SK018-R08 (`thiserror` vs `anyhow`)**: Use typed error enums in public library APIs; reserve `anyhow::Result` for application binaries.

## Kotlin Checklist

- **SK018-R12 (No empty or log-only `catch`)**: Either recover with a fallback domain value, wrap and rethrow, or return a typed `Result`.
- **SK018-R13 / R14 (Preserve coroutine cancellation)**: Never swallow `CancellationException` inside `try`/`catch` or `runCatching` in `suspend` functions.
