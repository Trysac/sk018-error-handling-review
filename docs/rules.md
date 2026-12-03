# Rules Reference (`SK018-R01` .. `SK018-R15`)

## Go Rules

### `SK018-R01` — Error discarded with `_`
- **What**: A function call assignment discards a return value with `_ = call(...)` or `_, _ = call(...)`.
- **Why**: Silently ignoring I/O, database, or filesystem errors hides partial failures and corrupt state.
- **Fix**: Capture `err`, check `if err != nil`, and either handle it or return `fmt.Errorf("...: %w", err)`.
- **Heuristic caveat**: Matches blank assignments from function calls on a single line; intentionally ignored best-effort cleanup calls should be documented or handled via a helper.

### `SK018-R02` — `fmt.Errorf` without `%w` when wrapping
- **What**: `fmt.Errorf` formats an `err` variable using `%v`, `%+v`, or `%s` instead of `%w`.
- **Why**: Formatting with `%v` converts the cause into plain text and breaks `errors.Is` and `errors.As` inspection upstream.
- **Fix**: Replace `%v` or `%s` with `%w` (`fmt.Errorf("context: %w", err)`).
- **Heuristic caveat**: If you intentionally want to hide an internal implementation error at an API boundary, document the boundary translation.

### `SK018-R03` — Direct comparison `err == ErrX` instead of `errors.Is`
- **What**: Comparing `err == target` or `err != target` against a non-`nil` sentinel error.
- **Why**: Direct equality fails as soon as any lower layer adds context with `fmt.Errorf("...: %w", err)`.
- **Fix**: Use `errors.Is(err, target)`.
- **Heuristic caveat**: Checks comparisons involving `err` or `*Err` identifiers against non-`nil` expressions.

### `SK018-R04` — Type assertion on error instead of `errors.As`
- **What**: Inspecting an error's concrete type with `err.(*MyError)` or `err.(MyError)`.
- **Why**: Type assertions fail on wrapped error chains.
- **Fix**: Declare `var target *MyError` and check `if errors.As(err, &target)`.
- **Heuristic caveat**: Flags `.(` assertions directly on `err`/`*Err` variables.

### `SK018-R05` — Log and return the same error
- **What**: Logging `err` (`log.Printf`, `slog.Error`, `logger.Error`) and immediately returning `err` in the same block.
- **Why**: Produces duplicate log entries at every layer of the call stack.
- **Fix**: Wrap and return the error with context, and log once at the top-level request or command handler.
- **Heuristic caveat**: Looks for an error log statement followed within three lines by `return err` or `return ..., err`.

### `SK018-R06` — `panic` in Go library code
- **What**: Calling `panic(...)` in a non-`main`, non-test Go package.
- **Why**: Libraries should not crash the caller's process on bad input or runtime failures.
- **Fix**: Return `(T, error)` and let `package main` decide whether a failure is fatal.
- **Heuristic caveat**: Ignored in `package main` and `*_test.go` files.

## Rust Rules

### `SK018-R07` — `unwrap` or `expect` outside tests
- **What**: Calling `.unwrap()` or `.expect(...)` in production Rust code.
- **Why**: Triggers a thread panic on `Err` or `None` instead of allowing graceful recovery.
- **Fix**: Propagate with `?`, use `let Some(v) = ... else`, or provide `.unwrap_or_else(...)`.
- **Heuristic caveat**: Automatically skipped in `tests/`, `*_test.rs`, `#[cfg(test)]` blocks, and `#[test]` functions.

### `SK018-R08` — `anyhow` in the public API of a library
- **What**: Returning `anyhow::Result` or `anyhow::Error` from a `pub fn` or `pub type` in library code.
- **Why**: Forces callers into type-erased errors and prevents exhaustive `match` handling.
- **Fix**: Define a concrete crate error enum implementing `std::error::Error` (or via `thiserror`).
- **Heuristic caveat**: Checked on library modules (skipped in `main.rs`, `bin/`, and tests).

### `SK018-R09` — `let _ =` on a fallible call
- **What**: Discarding the return value of a function call via `let _ = call(...)`.
- **Why**: Silences `#[must_use]` warnings on `Result` values without handling failure.
- **Fix**: Propagate with `?` or explicitly inspect the `Err` case.
- **Heuristic caveat**: Matches `let _ =` assignments of function calls (excluding infallible `write!`/`writeln!` to `String`).

### `SK018-R10` — `Box<dyn Error>` in public API
- **What**: Using `Box<dyn Error>` or `Box<dyn std::error::Error>` in a `pub fn` or `pub type` signature.
- **Why**: Erases error structure for downstream library consumers.
- **Fix**: Return a typed error enum implementing `std::error::Error`.
- **Heuristic caveat**: Checked on `pub fn`, `pub async fn`, and `pub type` declarations.

### `SK018-R11` — `map_err(|_| ...)` discarding the error cause
- **What**: Transforming an error with `.map_err(|_| ...)` and dropping the underlying error value.
- **Why**: Destroys root-cause diagnostics and `Error::source()` chains.
- **Fix**: Capture the source error (`.map_err(|err| Error::Io(err))` or `.map_err(Error::Io)`).
- **Heuristic caveat**: Flags `.map_err(|_|` and `.map_err(|_:` closures.

## Kotlin Rules

### `SK018-R12` — Empty `catch` or log-only `catch`
- **What**: A `catch` block with an empty body `{}` or a single logging statement (`println`, `log.*`, `logger.*`, `printStackTrace`).
- **Why**: Swallows exceptions and leaves the caller running with broken invariants.
- **Fix**: Translate into a domain `Result`/sealed state or rethrow with context.
- **Heuristic caveat**: Inspects single-line and short multi-line `catch` blocks.

### `SK018-R13` — `CancellationException` swallowed
- **What**: Catching `CancellationException` without rethrowing it.
- **Why**: Breaks Kotlin structured concurrency by preventing parent coroutines from cancelling cleanly.
- **Fix**: Always rethrow `CancellationException` (`throw e`).
- **Heuristic caveat**: Inspects `catch (... CancellationException)` blocks that lack a `throw` statement.

### `SK018-R14` — `runCatching` capturing coroutine cancellation
- **What**: Using `runCatching { ... }` in a `suspend` function or coroutine block without rethrowing `CancellationException`.
- **Why**: `runCatching` catches `Throwable`, including `CancellationException`, which silently breaks coroutine cancellation.
- **Fix**: Add `.onFailure { if (it is CancellationException) throw it }` or replace with a specific `try`/`catch`.
- **Heuristic caveat**: Triggered when `runCatching` appears in files with coroutine/suspending calls and no `CancellationException` rethrow is nearby.

### `SK018-R15` — `!!` not-null assertion outside tests
- **What**: Using the `!!` operator in non-test Kotlin source files.
- **Why**: Throws an unhelpful `NullPointerException` at runtime when a value is unexpectedly `null`.
- **Fix**: Use `?.`, `?:`, smart casts, or `requireNotNull(value) { "explanation" }`.
- **Heuristic caveat**: Ignored in `*Test.kt`, `*Tests.kt`, `test/` paths, and `@Test`-annotated functions.
