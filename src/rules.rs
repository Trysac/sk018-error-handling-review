//! Rule definitions and per-language static analysis heuristics (`SK018-R01` .. `SK018-R15`).

use crate::{Finding, Language, Severity};

/// Stable rule identifier (`SK018-R01` through `SK018-R15`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RuleId {
    /// Go: discarded error with `_`.
    R01,
    /// Go: `fmt.Errorf` without `%w` when wrapping an error.
    R02,
    /// Go: direct `err == ErrX` comparison instead of `errors.Is`.
    R03,
    /// Go: type assertion on an error instead of `errors.As`.
    R04,
    /// Go: logging and returning the same error.
    R05,
    /// Go: `panic` in library code.
    R06,
    /// Rust: `unwrap` or `expect` outside tests.
    R07,
    /// Rust: `anyhow` in the public API of a library.
    R08,
    /// Rust: `let _ =` discarding a `Result`.
    R09,
    /// Rust: `Box<dyn Error>` in the public API.
    R10,
    /// Rust: `map_err(|_| ...)` discarding the underlying cause.
    R11,
    /// Kotlin: empty `catch` or log-only `catch`.
    R12,
    /// Kotlin: swallowed `CancellationException`.
    R13,
    /// Kotlin: `runCatching` capturing coroutine cancellation.
    R14,
    /// Kotlin: `!!` not-null assertion outside tests.
    R15,
}

impl RuleId {
    /// Returns the canonical string identifier (`SK018-R01` .. `SK018-R15`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::R01 => "SK018-R01",
            Self::R02 => "SK018-R02",
            Self::R03 => "SK018-R03",
            Self::R04 => "SK018-R04",
            Self::R05 => "SK018-R05",
            Self::R06 => "SK018-R06",
            Self::R07 => "SK018-R07",
            Self::R08 => "SK018-R08",
            Self::R09 => "SK018-R09",
            Self::R10 => "SK018-R10",
            Self::R11 => "SK018-R11",
            Self::R12 => "SK018-R12",
            Self::R13 => "SK018-R13",
            Self::R14 => "SK018-R14",
            Self::R15 => "SK018-R15",
        }
    }
}

/// Static metadata for a review rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuleDefinition {
    /// Rule identifier.
    pub id: RuleId,
    /// Target ecosystem.
    pub language: Language,
    /// Default severity.
    pub severity: Severity,
    /// Short human-readable summary.
    pub title: &'static str,
    /// Idiomatic fix instruction.
    pub fix: &'static str,
}

const RULES: [RuleDefinition; 15] = [
    RuleDefinition {
        id: RuleId::R01,
        language: Language::Go,
        severity: Severity::Error,
        title: "Error return value discarded with blank identifier `_`.",
        fix: "Check the returned `err` value and handle or wrap it with `fmt.Errorf(\"...: %w\", err)`.",
    },
    RuleDefinition {
        id: RuleId::R02,
        language: Language::Go,
        severity: Severity::Error,
        title: "`fmt.Errorf` wraps an error without the `%w` verb, losing the error chain.",
        fix: "Replace `%v` or `%s` with `%w` in `fmt.Errorf(\"...: %w\", err)` so callers can use `errors.Is`/`errors.As`.",
    },
    RuleDefinition {
        id: RuleId::R03,
        language: Language::Go,
        severity: Severity::Error,
        title: "Direct equality comparison `err == ErrX` fails on wrapped errors.",
        fix: "Use `errors.Is(err, target)` instead of `==` or `!=` on sentinel errors.",
    },
    RuleDefinition {
        id: RuleId::R04,
        language: Language::Go,
        severity: Severity::Error,
        title: "Direct type assertion on `err` fails when the error is wrapped.",
        fix: "Declare a target variable and use `errors.As(err, &target)` instead of `err.(Type)`.",
    },
    RuleDefinition {
        id: RuleId::R05,
        language: Language::Go,
        severity: Severity::Error,
        title: "Error is both logged and returned, causing duplicate log entries upstream.",
        fix: "Either return the wrapped error (`fmt.Errorf(\"...: %w\", err)`) or log and handle it at the top boundary.",
    },
    RuleDefinition {
        id: RuleId::R06,
        language: Language::Go,
        severity: Severity::Error,
        title: "`panic` called in Go library code instead of returning an `error`.",
        fix: "Return an explicit `error` value from library functions and reserve `panic` for unrecoverable startup bugs in `main`.",
    },
    RuleDefinition {
        id: RuleId::R07,
        language: Language::Rust,
        severity: Severity::Error,
        title: "`.unwrap()` or `.expect(...)` used in non-test Rust code.",
        fix: "Propagate with `?`, provide a fallback with `.unwrap_or_else(...)`, or return a typed `Result`.",
    },
    RuleDefinition {
        id: RuleId::R08,
        language: Language::Rust,
        severity: Severity::Error,
        title: "`anyhow` type exposed in the public API of a Rust library.",
        fix: "Define a dedicated error enum (for example with `thiserror` or `std::error::Error`) for public library signatures.",
    },
    RuleDefinition {
        id: RuleId::R09,
        language: Language::Rust,
        severity: Severity::Error,
        title: "`let _ =` discards a potentially failing `Result` without handling it.",
        fix: "Propagate the `Result` with `?` or explicitly match/inspect the `Err` branch.",
    },
    RuleDefinition {
        id: RuleId::R10,
        language: Language::Rust,
        severity: Severity::Error,
        title: "`Box<dyn Error>` used in a public Rust API signature, erasing concrete error types.",
        fix: "Return a concrete crate `Error` enum implementing `std::error::Error`.",
    },
    RuleDefinition {
        id: RuleId::R11,
        language: Language::Rust,
        severity: Severity::Error,
        title: "`.map_err(|_| ...)` discards the original error cause.",
        fix: "Bind the original error (`.map_err(|source| Error::Context { source })`) and expose it via `Error::source`.",
    },
    RuleDefinition {
        id: RuleId::R12,
        language: Language::Kotlin,
        severity: Severity::Error,
        title: "`catch` block is empty or only logs the exception without recovery or rethrow.",
        fix: "Handle or translate the exception into a domain result, or rethrow it with context.",
    },
    RuleDefinition {
        id: RuleId::R13,
        language: Language::Kotlin,
        severity: Severity::Error,
        title: "`CancellationException` is caught and swallowed, breaking structured concurrency.",
        fix: "Rethrow `CancellationException` immediately (`if (e is CancellationException) throw e`).",
    },
    RuleDefinition {
        id: RuleId::R14,
        language: Language::Kotlin,
        severity: Severity::Error,
        title: "`runCatching` captures `CancellationException` in coroutine/suspending code.",
        fix: "Rethrow `CancellationException` via `.onFailure { if (it is CancellationException) throw it }` or use a targeted `try`/`catch`.",
    },
    RuleDefinition {
        id: RuleId::R15,
        language: Language::Kotlin,
        severity: Severity::Error,
        title: "Not-null assertion `!!` used outside test code, risking `NullPointerException`.",
        fix: "Use safe calls (`?.`), Elvis (`?:`), `requireNotNull(value) { ... }`, or smart casts.",
    },
];

/// Returns the complete static table of 15 rules.
#[must_use]
pub const fn all_rules() -> &'static [RuleDefinition] {
    &RULES
}

/// Returns rules filtered by [`Language`].
#[must_use]
pub fn rules_for_language(language: Language) -> Vec<RuleDefinition> {
    RULES
        .iter()
        .copied()
        .filter(|r| r.language == language)
        .collect()
}

/// Looks up the static [`RuleDefinition`] for a [`RuleId`].
#[must_use]
pub fn definition(id: RuleId) -> &'static RuleDefinition {
    let idx = match id {
        RuleId::R01 => 0,
        RuleId::R02 => 1,
        RuleId::R03 => 2,
        RuleId::R04 => 3,
        RuleId::R05 => 4,
        RuleId::R06 => 5,
        RuleId::R07 => 6,
        RuleId::R08 => 7,
        RuleId::R09 => 8,
        RuleId::R10 => 9,
        RuleId::R11 => 10,
        RuleId::R12 => 11,
        RuleId::R13 => 12,
        RuleId::R14 => 13,
        RuleId::R15 => 14,
    };
    &RULES[idx]
}

/// Scans file content for a known language and returns unsorted findings.
#[must_use]
pub fn scan_content(file_label: &str, content: &str, language: Language) -> Vec<Finding> {
    match language {
        Language::Go => scan_go(file_label, content),
        Language::Rust => scan_rust(file_label, content),
        Language::Kotlin => scan_kotlin(file_label, content),
    }
}

fn make_finding(file: &str, line: usize, id: RuleId, snippet: &str) -> Finding {
    let def = definition(id);
    Finding {
        file: file.to_string(),
        line,
        rule_id: id,
        language: def.language,
        severity: def.severity,
        message: def.title.to_string(),
        fix: def.fix.to_string(),
        snippet: snippet.trim().to_string(),
    }
}

fn strip_line_comment(line: &str) -> &str {
    if let Some(idx) = line.find("//") {
        &line[..idx]
    } else {
        line
    }
}

fn scan_go(file: &str, content: &str) -> Vec<Finding> {
    let mut findings = Vec::new();
    let lines: Vec<&str> = content.lines().collect();
    let is_test_file = file.ends_with("_test.go");
    let is_main_pkg = lines
        .iter()
        .any(|l| strip_line_comment(l).trim() == "package main");

    let mut last_logged_err_line: Option<usize> = None;

    for (idx, raw_line) in lines.iter().enumerate() {
        let line_no = idx + 1;
        let code = strip_line_comment(raw_line).trim();
        if code.is_empty() {
            continue;
        }
        if code == "}" {
            last_logged_err_line = None;
        }

        // SK018-R01: discarded error with `_ = ...` or `_, _ = ...`
        if is_go_discarded_error(code) {
            findings.push(make_finding(file, line_no, RuleId::R01, raw_line));
        }

        // SK018-R02: fmt.Errorf without %w when passing an err argument
        if is_go_errorf_without_w(code) {
            findings.push(make_finding(file, line_no, RuleId::R02, raw_line));
        }

        // SK018-R03: direct comparison `err == ErrX` or `err != ErrX`
        if is_go_direct_err_comparison(code) {
            findings.push(make_finding(file, line_no, RuleId::R03, raw_line));
        }

        // SK018-R04: type assertion `err.(...)` instead of `errors.As`
        if is_go_err_type_assertion(code) {
            findings.push(make_finding(file, line_no, RuleId::R04, raw_line));
        }

        // Track logging of `err` for SK018-R05
        if is_go_error_log(code) {
            last_logged_err_line = Some(line_no);
        } else if let Some(log_line) = last_logged_err_line
            && line_no <= log_line + 3
            && is_go_return_err(code)
        {
            findings.push(make_finding(file, line_no, RuleId::R05, raw_line));
            last_logged_err_line = None;
        }

        // SK018-R06: panic(...) in library code
        if !is_test_file && !is_main_pkg && is_go_panic_call(code) {
            findings.push(make_finding(file, line_no, RuleId::R06, raw_line));
        }
    }

    findings
}

fn is_go_discarded_error(code: &str) -> bool {
    if let Some(rhs) = code.strip_prefix("_ =") {
        let rhs = rhs.trim();
        return rhs.contains('(') && rhs.contains(')');
    }
    if let Some((_, rhs)) = code.split_once('=')
        && !code.contains("==")
        && !code.contains("!=")
    {
        let lhs = code
            .split('=')
            .next()
            .unwrap_or("")
            .trim()
            .trim_end_matches(':')
            .trim();
        let rhs = rhs.trim();
        if (lhs.ends_with(", _") || lhs == "_") && rhs.contains('(') && rhs.contains(')') {
            return true;
        }
    }
    false
}

fn is_go_errorf_without_w(code: &str) -> bool {
    let Some(pos) = code.find("fmt.Errorf(") else {
        return false;
    };
    let args = &code[pos + "fmt.Errorf(".len()..];
    if args.contains("%w") {
        return false;
    }
    let has_format_verb = args.contains("%v") || args.contains("%s") || args.contains("%+v");
    let mentions_err = args.contains(", err") || args.contains(",err") || args.contains("err)");
    has_format_verb && mentions_err
}

fn is_go_direct_err_comparison(code: &str) -> bool {
    for op in ["==", "!="] {
        if let Some((left, right)) = code.split_once(op) {
            let lhs = left
                .trim()
                .trim_start_matches("if ")
                .trim_start_matches('(')
                .trim();
            let rhs = right
                .trim()
                .split(['{', ')', ';', '&', '|'])
                .next()
                .unwrap_or("")
                .trim();
            if (lhs == "err" || lhs.ends_with("Err")) && !rhs.is_empty() && rhs != "nil" {
                return true;
            }
            if (rhs == "err" || rhs.ends_with("Err"))
                && !lhs.is_empty()
                && lhs != "nil"
                && !lhs.contains("errors.Is")
            {
                return true;
            }
        }
    }
    false
}

fn is_go_err_type_assertion(code: &str) -> bool {
    if code.contains("errors.As(") {
        return false;
    }
    code.contains("err.(") || code.contains("Err.(")
}

fn is_go_error_log(code: &str) -> bool {
    let is_logger = code.starts_with("log.")
        || code.starts_with("logger.")
        || code.starts_with("slog.")
        || code.contains("log.Print")
        || code.contains("log.Error")
        || code.contains("slog.Error");
    is_logger && (code.contains("err)") || code.contains(", err") || code.contains("err,"))
}

fn is_go_return_err(code: &str) -> bool {
    if !code.starts_with("return ") {
        return false;
    }
    code == "return err" || code.ends_with(", err")
}

fn is_go_panic_call(code: &str) -> bool {
    code.starts_with("panic(")
        || code.contains(" panic(")
        || code.contains("\tpanic(")
        || code.contains("{panic(")
}

fn scan_rust(file: &str, content: &str) -> Vec<Finding> {
    let mut findings = Vec::new();
    let lines: Vec<&str> = content.lines().collect();
    let is_test_path = is_rust_test_file(file);
    let is_library_file = !file.ends_with("main.rs") && !file.contains("/bin/") && !is_test_path;

    let mut test_start_depth: Option<i32> = None;
    let mut pending_test_attr = false;
    let mut brace_depth: i32 = 0;

    for (idx, raw_line) in lines.iter().enumerate() {
        let line_no = idx + 1;
        let code = strip_line_comment(raw_line).trim();

        if code.starts_with("#[cfg(test)]") || code.starts_with("#[test]") {
            pending_test_attr = true;
        }

        let open_braces = i32::try_from(code.chars().filter(|&c| c == '{').count()).unwrap_or(0);
        let close_braces = i32::try_from(code.chars().filter(|&c| c == '}').count()).unwrap_or(0);

        if pending_test_attr && open_braces > 0 && test_start_depth.is_none() {
            test_start_depth = Some(brace_depth);
            pending_test_attr = false;
        }

        let in_test_scope = is_test_path || pending_test_attr || test_start_depth.is_some();

        if !code.is_empty() {
            // SK018-R07: unwrap / expect outside tests
            if !in_test_scope && (code.contains(".unwrap()") || code.contains(".expect(")) {
                findings.push(make_finding(file, line_no, RuleId::R07, raw_line));
            }

            // SK018-R08: anyhow in public library API
            if is_library_file && is_rust_pub_anyhow(code) {
                findings.push(make_finding(file, line_no, RuleId::R08, raw_line));
            }

            // SK018-R09: `let _ =` discarding a Result
            if is_rust_discarded_result(code) {
                findings.push(make_finding(file, line_no, RuleId::R09, raw_line));
            }

            // SK018-R10: `Box<dyn Error>` in public API
            if is_rust_pub_box_dyn_error(code) {
                findings.push(make_finding(file, line_no, RuleId::R10, raw_line));
            }

            // SK018-R11: `.map_err(|_| ...)` losing error cause
            if is_rust_map_err_discard(code) {
                findings.push(make_finding(file, line_no, RuleId::R11, raw_line));
            }
        }

        brace_depth = brace_depth + open_braces - close_braces;
        if let Some(start) = test_start_depth
            && brace_depth <= start
        {
            test_start_depth = None;
        }
    }

    findings
}

fn is_rust_test_file(file: &str) -> bool {
    file.ends_with("_test.rs")
        || file.ends_with("/tests.rs")
        || file.contains("/tests/")
        || (file.starts_with("tests/") && !file.starts_with("tests/fixtures/"))
}

fn is_rust_pub_anyhow(code: &str) -> bool {
    let is_pub_sig = code.starts_with("pub fn ")
        || code.starts_with("pub async fn ")
        || code.starts_with("pub type ");
    is_pub_sig && (code.contains("anyhow::Result") || code.contains("anyhow::Error"))
}

fn is_rust_discarded_result(code: &str) -> bool {
    let Some(rhs) = code.strip_prefix("let _ =") else {
        return false;
    };
    let rhs = rhs.trim();
    // Writing to an in-memory String via `write!` is infallible convention, whereas I/O or general calls are fallible.
    rhs.contains('(')
        && rhs.contains(')')
        && !rhs.starts_with("write!(")
        && !rhs.starts_with("writeln!(")
}

fn is_rust_pub_box_dyn_error(code: &str) -> bool {
    let is_pub_sig = code.starts_with("pub fn ")
        || code.starts_with("pub async fn ")
        || code.starts_with("pub type ");
    is_pub_sig
        && (code.contains("Box<dyn Error")
            || code.contains("Box<dyn std::error::Error")
            || code.contains("Box<dyn core::error::Error"))
}

fn is_rust_map_err_discard(code: &str) -> bool {
    code.contains(".map_err(|_|") || code.contains(".map_err(|_:")
}

fn scan_kotlin(file: &str, content: &str) -> Vec<Finding> {
    let mut findings = Vec::new();
    let lines: Vec<&str> = content.lines().collect();
    let is_test_path = is_kotlin_test_file(file);
    let has_suspend_context = content.contains("suspend ")
        || content.contains("coroutineScope")
        || content.contains("launch")
        || content.contains("async");

    let mut in_test_fn = false;

    for (idx, raw_line) in lines.iter().enumerate() {
        let line_no = idx + 1;
        let code = strip_line_comment(raw_line).trim();
        if code.is_empty() {
            continue;
        }

        if code.starts_with("@Test") || code.starts_with("@kotlin.test.Test") {
            in_test_fn = true;
        }

        // SK018-R12: empty catch or log-only catch
        if is_kotlin_empty_or_log_only_catch(&lines, idx) {
            findings.push(make_finding(file, line_no, RuleId::R12, raw_line));
        }

        // SK018-R13: CancellationException caught and swallowed
        if is_kotlin_swallowed_cancellation(&lines, idx) {
            findings.push(make_finding(file, line_no, RuleId::R13, raw_line));
        }

        // SK018-R14: runCatching capturing cancellation without rethrowing CancellationException
        if is_kotlin_runcatching_cancellation(&lines, idx, has_suspend_context) {
            findings.push(make_finding(file, line_no, RuleId::R14, raw_line));
        }

        // SK018-R15: `!!` outside test code
        if !is_test_path && !in_test_fn && contains_kotlin_not_null_assertion(code) {
            findings.push(make_finding(file, line_no, RuleId::R15, raw_line));
        }

        if in_test_fn && code == "}" {
            in_test_fn = false;
        }
    }

    findings
}

fn is_kotlin_test_file(file: &str) -> bool {
    file.ends_with("Test.kt")
        || file.ends_with("Tests.kt")
        || file.contains("/test/")
        || file.starts_with("test/")
        || (file.starts_with("tests/") && !file.starts_with("tests/fixtures/"))
}

fn is_kotlin_empty_or_log_only_catch(lines: &[&str], idx: usize) -> bool {
    let code = strip_line_comment(lines[idx]).trim();
    let Some(catch_pos) = code.find("catch") else {
        return false;
    };
    let after_catch = &code[catch_pos..];
    if !after_catch.contains('(') {
        return false;
    }
    if after_catch.contains("CancellationException") {
        return false;
    }

    // Single-line catch block after `catch`: `catch (e: Exception) {}`
    if let Some((_, after_open)) = after_catch.split_once('{')
        && let Some((body, _)) = after_open.split_once('}')
    {
        let trimmed = body.trim();
        return trimmed.is_empty() || is_kotlin_log_statement(trimmed);
    }

    // Multi-line catch block
    let mut body_statements = Vec::new();
    for next in lines.iter().skip(idx + 1).take(5) {
        let stmt = strip_line_comment(next).trim();
        if stmt.is_empty() {
            continue;
        }
        if stmt.starts_with('}') {
            break;
        }
        body_statements.push(stmt);
    }

    if body_statements.is_empty() {
        return code.ends_with('{');
    }
    body_statements.len() == 1 && is_kotlin_log_statement(body_statements[0])
}

fn is_kotlin_log_statement(stmt: &str) -> bool {
    stmt.starts_with("logger.")
        || stmt.starts_with("log.")
        || stmt.starts_with("println(")
        || stmt.starts_with("e.printStackTrace(")
}

fn is_kotlin_swallowed_cancellation(lines: &[&str], idx: usize) -> bool {
    let code = strip_line_comment(lines[idx]).trim();
    if !code.contains("catch") || !code.contains("CancellationException") {
        return false;
    }
    let window: String = lines
        .iter()
        .skip(idx)
        .take(5)
        .map(|l| strip_line_comment(l).trim())
        .collect::<Vec<_>>()
        .join(" ");
    !window.contains("throw ")
}

fn is_kotlin_runcatching_cancellation(
    lines: &[&str],
    idx: usize,
    has_suspend_context: bool,
) -> bool {
    let code = strip_line_comment(lines[idx]).trim();
    if !code.contains("runCatching") {
        return false;
    }
    let window: String = lines
        .iter()
        .skip(idx)
        .take(5)
        .map(|l| strip_line_comment(l).trim())
        .collect::<Vec<_>>()
        .join(" ");

    if window.contains("CancellationException") && window.contains("throw") {
        return false;
    }

    has_suspend_context
        || window.contains("suspend")
        || window.contains("delay(")
        || window.contains("withContext(")
        || window.contains("await(")
}

fn contains_kotlin_not_null_assertion(code: &str) -> bool {
    let mut in_string = false;
    let chars: Vec<char> = code.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '"' && (i == 0 || chars[i - 1] != '\\') {
            in_string = !in_string;
        } else if !in_string && i + 1 < chars.len() && chars[i] == '!' && chars[i + 1] == '!' {
            return true;
        }
        i += 1;
    }
    false
}
