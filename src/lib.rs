// The README is the crate documentation, so its usage example runs as a doc test.
#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

pub mod rules;

use std::fmt::{self, Write as _};
use std::fs;
use std::path::{Path, PathBuf};

pub use crate::rules::{
    RuleDefinition, RuleId, all_rules, definition, rules_for_language, scan_content,
};

/// Maximum allowed source file size in bytes (2 MiB).
pub const MAX_SOURCE_BYTES: usize = 2 * 1024 * 1024;

/// Maximum directory recursion depth when traversing scan paths.
pub const MAX_DIRECTORY_DEPTH: usize = 32;

/// Maximum number of files scanned in a single invocation.
pub const MAX_SCANNED_FILES: usize = 4096;

/// Supported target programming languages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Language {
    /// Go source files (`.go`).
    Go,
    /// Rust source files (`.rs`).
    Rust,
    /// Kotlin source files (`.kt`).
    Kotlin,
}

impl Language {
    /// Returns the canonical lowercase identifier (`go`, `rust`, or `kotlin`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Go => "go",
            Self::Rust => "rust",
            Self::Kotlin => "kotlin",
        }
    }

    /// Detects the language from a file path extension.
    #[must_use]
    pub fn from_path(path: &Path) -> Option<Self> {
        let ext = path.extension()?.to_str()?;
        match ext {
            "go" => Some(Self::Go),
            "rs" => Some(Self::Rust),
            "kt" | "kts" => Some(Self::Kotlin),
            _ => None,
        }
    }
}

/// Language filter accepted by the CLI (`go`, `rust`, `kotlin`, or `auto`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LanguageFilter {
    /// Automatically detect language from file extensions.
    Auto,
    /// Restrict to a specific language.
    Specific(Language),
}

impl LanguageFilter {
    /// Parses a `--lang` value.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidLanguage`] when the string is not `go`, `rust`, `kotlin`, or `auto`.
    pub fn parse(raw: &str) -> Result<Self, Error> {
        match raw.trim() {
            "auto" => Ok(Self::Auto),
            "go" => Ok(Self::Specific(Language::Go)),
            "rust" | "rs" => Ok(Self::Specific(Language::Rust)),
            "kotlin" | "kt" => Ok(Self::Specific(Language::Kotlin)),
            other => Err(Error::InvalidLanguage(truncate_input(other))),
        }
    }

    /// Checks whether a detected [`Language`] matches this filter.
    #[must_use]
    pub const fn matches(self, lang: Language) -> bool {
        match self {
            Self::Auto => true,
            Self::Specific(expected) => matches!(
                (expected, lang),
                (Language::Go, Language::Go)
                    | (Language::Rust, Language::Rust)
                    | (Language::Kotlin, Language::Kotlin)
            ),
        }
    }
}

/// Finding severity level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    /// Advisory warning.
    Warning,
    /// Actionable error-handling defect.
    Error,
}

impl Severity {
    /// Returns the lowercase wire label (`warn` or `error`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Warning => "warn",
            Self::Error => "error",
        }
    }

    /// Parses `--fail-on` threshold values (`error` or `warn`).
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidSeverity`] if the value is not `error` or `warn`.
    pub fn parse_fail_on(raw: &str) -> Result<Self, Error> {
        match raw.trim() {
            "error" => Ok(Self::Error),
            "warn" | "warning" => Ok(Self::Warning),
            other => Err(Error::InvalidSeverity(truncate_input(other))),
        }
    }

    /// Returns `true` when a finding of `self` meets or exceeds `threshold`.
    #[must_use]
    pub const fn triggers_failure(self, threshold: Self) -> bool {
        match threshold {
            Self::Warning => true,
            Self::Error => matches!(self, Self::Error),
        }
    }
}

/// Output rendering format (`json` or `md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// Deterministic JSON document.
    Json,
    /// Deterministic Markdown report.
    Markdown,
}

impl Format {
    /// Returns the canonical flag name (`json` or `md`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Json => "json",
            Self::Markdown => "md",
        }
    }

    /// Parses `--format` (`json` or `md`).
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidFormat`] when the format is unknown.
    pub fn parse(raw: &str) -> Result<Self, Error> {
        match raw.trim() {
            "json" => Ok(Self::Json),
            "md" | "markdown" => Ok(Self::Markdown),
            other => Err(Error::InvalidFormat(truncate_input(other))),
        }
    }
}

/// A single static analysis finding.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    /// Relative or normalized POSIX path of the inspected file.
    pub file: String,
    /// 1-based line number.
    pub line: usize,
    /// Rule identifier (`SK018-R01` .. `SK018-R15`).
    pub rule_id: RuleId,
    /// Language of the inspected file.
    pub language: Language,
    /// Severity level.
    pub severity: Severity,
    /// Concise explanation of what matched.
    pub message: String,
    /// Idiomatic remediation suggestion.
    pub fix: String,
    /// Trimmed source line snippet.
    pub snippet: String,
}

/// Complete scan report across one or more paths.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanReport {
    /// Deterministically sorted findings.
    pub findings: Vec<Finding>,
    /// Number of files inspected.
    pub files_scanned: usize,
}

impl ScanReport {
    /// Counts findings with [`Severity::Error`].
    #[must_use]
    pub fn error_count(&self) -> usize {
        self.findings
            .iter()
            .filter(|f| f.severity == Severity::Error)
            .count()
    }

    /// Counts findings with [`Severity::Warning`].
    #[must_use]
    pub fn warning_count(&self) -> usize {
        self.findings
            .iter()
            .filter(|f| f.severity == Severity::Warning)
            .count()
    }

    /// Computes the process exit code (`0` or `1`) for the given failure threshold.
    #[must_use]
    pub fn exit_code(&self, fail_on: Severity) -> i32 {
        i32::from(
            self.findings
                .iter()
                .any(|f| f.severity.triggers_failure(fail_on)),
        )
    }

    /// Formats the report in the requested [`Format`].
    #[must_use]
    pub fn render(&self, format: Format) -> String {
        match format {
            Format::Json => self.render_json(),
            Format::Markdown => self.render_markdown(),
        }
    }

    fn render_json(&self) -> String {
        let mut out = String::new();
        out.push_str("{\n");
        let _ = writeln!(out, "  \"files_scanned\": {},", self.files_scanned);
        let _ = writeln!(out, "  \"error_count\": {},", self.error_count());
        let _ = writeln!(out, "  \"warning_count\": {},", self.warning_count());
        if self.findings.is_empty() {
            out.push_str("  \"findings\": []\n}\n");
            return out;
        }
        out.push_str("  \"findings\": [\n");
        for (idx, finding) in self.findings.iter().enumerate() {
            out.push_str("    {\n");
            let _ = writeln!(out, "      \"file\": \"{}\",", escape_json(&finding.file));
            let _ = writeln!(out, "      \"line\": {},", finding.line);
            let _ = writeln!(out, "      \"rule\": \"{}\",", finding.rule_id.as_str());
            let _ = writeln!(
                out,
                "      \"language\": \"{}\",",
                finding.language.as_str()
            );
            let _ = writeln!(
                out,
                "      \"severity\": \"{}\",",
                finding.severity.as_str()
            );
            let _ = writeln!(
                out,
                "      \"message\": \"{}\",",
                escape_json(&finding.message)
            );
            let _ = writeln!(out, "      \"fix\": \"{}\",", escape_json(&finding.fix));
            let _ = writeln!(
                out,
                "      \"snippet\": \"{}\"",
                escape_json(&finding.snippet)
            );
            if idx + 1 == self.findings.len() {
                out.push_str("    }\n");
            } else {
                out.push_str("    },\n");
            }
        }
        out.push_str("  ]\n}\n");
        out
    }

    fn render_markdown(&self) -> String {
        let mut out = String::new();
        out.push_str("# Error Handling Review Report\n\n");
        let _ = writeln!(
            out,
            "Findings: {} (errors: {}, warnings: {})",
            self.findings.len(),
            self.error_count(),
            self.warning_count()
        );
        if self.findings.is_empty() {
            out.push_str("\nNo error-handling issues found.\n");
            return out;
        }
        out.push('\n');
        for finding in &self.findings {
            let _ = writeln!(
                out,
                "- `{}:{}` **{}** [{}] {}\n  Fix: {}",
                finding.file,
                finding.line,
                finding.rule_id.as_str(),
                finding.severity.as_str(),
                finding.message,
                finding.fix
            );
        }
        out
    }
}

/// Structured library error with a stable machine-readable code.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// Input arguments are empty or malformed.
    Usage(String),
    /// Unknown `--lang` option.
    InvalidLanguage(String),
    /// Unknown `--format` option.
    InvalidFormat(String),
    /// Unknown `--fail-on` option.
    InvalidSeverity(String),
    /// Input exceeds [`MAX_SOURCE_BYTES`].
    InputTooLarge {
        /// Path label.
        path: String,
        /// Observed byte count.
        size: usize,
        /// Configured byte limit.
        limit: usize,
    },
    /// Directory walk exceeded [`MAX_DIRECTORY_DEPTH`].
    DirectoryDepthExceeded {
        /// Path label.
        path: String,
        /// Configured depth limit.
        limit: usize,
    },
    /// File count exceeded [`MAX_SCANNED_FILES`].
    TooManyFiles {
        /// Configured file count limit.
        limit: usize,
    },
    /// A path could not be read from disk.
    Io {
        /// Path label.
        path: String,
        /// Reason string.
        reason: String,
    },
}

impl Error {
    /// Stable machine-readable error code.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Usage(_) => "ERR_USAGE",
            Self::InvalidLanguage(_) => "ERR_INVALID_LANGUAGE",
            Self::InvalidFormat(_) => "ERR_INVALID_FORMAT",
            Self::InvalidSeverity(_) => "ERR_INVALID_SEVERITY",
            Self::InputTooLarge { .. } => "ERR_INPUT_TOO_LARGE",
            Self::DirectoryDepthExceeded { .. } => "ERR_DIRECTORY_DEPTH",
            Self::TooManyFiles { .. } => "ERR_TOO_MANY_FILES",
            Self::Io { .. } => "ERR_IO",
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(msg) => write!(f, "[{code}] {msg}", code = self.code()),
            Self::InvalidLanguage(val) => write!(
                f,
                "[{}] unsupported language '{}' (expected go, rust, kotlin, or auto)",
                self.code(),
                val
            ),
            Self::InvalidFormat(val) => write!(
                f,
                "[{}] unsupported format '{}' (expected json or md)",
                self.code(),
                val
            ),
            Self::InvalidSeverity(val) => write!(
                f,
                "[{}] unsupported fail-on severity '{}' (expected error or warn)",
                self.code(),
                val
            ),
            Self::InputTooLarge { path, size, limit } => write!(
                f,
                "[{}] file '{}' is {} bytes, exceeding limit of {} bytes",
                self.code(),
                path,
                size,
                limit
            ),
            Self::DirectoryDepthExceeded { path, limit } => write!(
                f,
                "[{}] directory depth at '{}' exceeds limit of {}",
                self.code(),
                path,
                limit
            ),
            Self::TooManyFiles { limit } => write!(
                f,
                "[{}] scan exceeded maximum of {} files",
                self.code(),
                limit
            ),
            Self::Io { path, reason } => {
                write!(f, "[{}] cannot read '{}': {}", self.code(), path, reason)
            }
        }
    }
}

impl std::error::Error for Error {}

/// Parsed CLI command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// `errreview scan <paths...> [--lang go|rust|kotlin|auto] [--format json|md] [--fail-on error|warn]`
    Scan {
        /// Target file or directory paths.
        paths: Vec<PathBuf>,
        /// Language filter.
        lang: LanguageFilter,
        /// Output format.
        format: Format,
        /// Failure severity threshold.
        fail_on: Severity,
    },
    /// `errreview rules [--lang go|rust|kotlin|auto] [--format json|md]`
    Rules {
        /// Language filter.
        lang: LanguageFilter,
        /// Output format.
        format: Format,
    },
}

/// Result of running a CLI invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliResponse {
    /// Process exit code (`0`, `1`, or `2`).
    pub exit_code: i32,
    /// Rendered stdout/stderr text.
    pub output: String,
}

/// Parses CLI arguments.
///
/// Accepts slices with or without a leading binary name (`errreview` or `error-handling-review`).
///
/// # Errors
///
/// Returns [`Error`] with exit code `2` semantics when flags or subcommands are invalid.
pub fn parse_args<I, S>(args: I) -> Result<Command, Error>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let collected: Vec<String> = args.into_iter().map(|s| s.as_ref().to_string()).collect();
    let mut slice = collected.as_slice();
    if let Some(first) = slice.first()
        && matches!(
            first.as_str(),
            "errreview" | "error-handling-review" | "trysac-error-handling-review"
        )
    {
        slice = &slice[1..];
    }

    let Some((subcmd, rest)) = slice.split_first() else {
        return Err(Error::Usage(
            "missing subcommand (expected 'scan' or 'rules')".to_string(),
        ));
    };

    match subcmd.as_str() {
        "scan" => parse_scan_args(rest),
        "rules" => parse_rules_args(rest),
        other => Err(Error::Usage(format!(
            "unknown subcommand '{}' (expected 'scan' or 'rules')",
            truncate_input(other)
        ))),
    }
}

fn parse_scan_args(args: &[String]) -> Result<Command, Error> {
    let mut paths = Vec::new();
    let mut lang = LanguageFilter::Auto;
    let mut format = Format::Markdown;
    let mut fail_on = Severity::Error;
    let mut idx = 0;

    while idx < args.len() {
        let token = args[idx].as_str();
        match token {
            "--lang" => {
                idx += 1;
                let Some(val) = args.get(idx) else {
                    return Err(Error::Usage("missing value for --lang".to_string()));
                };
                lang = LanguageFilter::parse(val)?;
            }
            "--format" => {
                idx += 1;
                let Some(val) = args.get(idx) else {
                    return Err(Error::Usage("missing value for --format".to_string()));
                };
                format = Format::parse(val)?;
            }
            opt if opt.starts_with("--format=") => {
                let val = &opt["--format=".len()..];
                format = Format::parse(val)?;
            }
            opt if opt.starts_with("--format ") => {
                let val = &opt["--format ".len()..];
                format = Format::parse(val)?;
            }
            "--fail-on" => {
                idx += 1;
                let Some(val) = args.get(idx) else {
                    return Err(Error::Usage("missing value for --fail-on".to_string()));
                };
                fail_on = Severity::parse_fail_on(val)?;
            }
            opt if opt.starts_with("--fail-on=") => {
                let val = &opt["--fail-on=".len()..];
                fail_on = Severity::parse_fail_on(val)?;
            }
            opt if opt.starts_with("--lang=") => {
                let val = &opt["--lang=".len()..];
                lang = LanguageFilter::parse(val)?;
            }
            flag if flag.starts_with("--") => {
                return Err(Error::Usage(format!(
                    "unknown flag '{}'",
                    truncate_input(flag)
                )));
            }
            path_str => {
                paths.push(PathBuf::from(path_str));
            }
        }
        idx += 1;
    }

    if paths.is_empty() {
        return Err(Error::Usage(
            "scan requires at least one file or directory path".to_string(),
        ));
    }

    Ok(Command::Scan {
        paths,
        lang,
        format,
        fail_on,
    })
}

fn parse_rules_args(args: &[String]) -> Result<Command, Error> {
    let mut lang = LanguageFilter::Auto;
    let mut format = Format::Markdown;
    let mut idx = 0;

    while idx < args.len() {
        let token = args[idx].as_str();
        match token {
            "--lang" => {
                idx += 1;
                let Some(val) = args.get(idx) else {
                    return Err(Error::Usage("missing value for --lang".to_string()));
                };
                lang = LanguageFilter::parse(val)?;
            }
            "--format" => {
                idx += 1;
                let Some(val) = args.get(idx) else {
                    return Err(Error::Usage("missing value for --format".to_string()));
                };
                format = Format::parse(val)?;
            }
            opt if opt.starts_with("--format=") => {
                let val = &opt["--format=".len()..];
                format = Format::parse(val)?;
            }
            opt if opt.starts_with("--format ") => {
                let val = &opt["--format ".len()..];
                format = Format::parse(val)?;
            }
            opt if opt.starts_with("--lang=") => {
                let val = &opt["--lang=".len()..];
                lang = LanguageFilter::parse(val)?;
            }
            other => {
                return Err(Error::Usage(format!(
                    "unexpected argument '{}' for 'rules'",
                    truncate_input(other)
                )));
            }
        }
        idx += 1;
    }

    Ok(Command::Rules { lang, format })
}

/// Executes a CLI invocation and returns its output and exit code (`0`, `1`, or `2`).
#[must_use]
pub fn run_cli<I, S>(args: I) -> CliResponse
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let cmd = match parse_args(args) {
        Ok(cmd) => cmd,
        Err(err) => {
            return CliResponse {
                exit_code: 2,
                output: format!("{err}\n"),
            };
        }
    };

    match cmd {
        Command::Scan {
            paths,
            lang,
            format,
            fail_on,
        } => match scan_paths(&paths, lang) {
            Ok(report) => CliResponse {
                exit_code: report.exit_code(fail_on),
                output: report.render(format),
            },
            Err(err) => CliResponse {
                exit_code: 2,
                output: format!("{err}\n"),
            },
        },
        Command::Rules { lang, format } => {
            let rules: Vec<RuleDefinition> = match lang {
                LanguageFilter::Auto => all_rules().to_vec(),
                LanguageFilter::Specific(specific) => rules_for_language(specific),
            };
            CliResponse {
                exit_code: 0,
                output: render_rules(&rules, format),
            }
        }
    }
}

fn render_rules(rules: &[RuleDefinition], format: Format) -> String {
    match format {
        Format::Json => {
            let mut out = String::from("[\n");
            for (idx, rule) in rules.iter().enumerate() {
                out.push_str("  {\n");
                let _ = writeln!(out, "    \"id\": \"{}\",", rule.id.as_str());
                let _ = writeln!(out, "    \"language\": \"{}\",", rule.language.as_str());
                let _ = writeln!(out, "    \"severity\": \"{}\",", rule.severity.as_str());
                let _ = writeln!(out, "    \"title\": \"{}\",", escape_json(rule.title));
                let _ = writeln!(out, "    \"fix\": \"{}\"", escape_json(rule.fix));
                if idx + 1 == rules.len() {
                    out.push_str("  }\n");
                } else {
                    out.push_str("  },\n");
                }
            }
            out.push_str("]\n");
            out
        }
        Format::Markdown => {
            let mut out = String::from("# Error Handling Review Rules\n\n");
            for rule in rules {
                let _ = writeln!(
                    out,
                    "- **{}** (`{}`, {}): {}\n  Fix: {}",
                    rule.id.as_str(),
                    rule.language.as_str(),
                    rule.severity.as_str(),
                    rule.title,
                    rule.fix
                );
            }
            out
        }
    }
}

/// Scans an in-memory source string with an explicit [`Language`].
///
/// # Errors
///
/// Returns [`Error::InputTooLarge`] if `content.len()` exceeds [`MAX_SOURCE_BYTES`].
pub fn scan_source(
    file_label: &str,
    content: &str,
    language: Language,
) -> Result<Vec<Finding>, Error> {
    if content.len() > MAX_SOURCE_BYTES {
        return Err(Error::InputTooLarge {
            path: truncate_input(file_label),
            size: content.len(),
            limit: MAX_SOURCE_BYTES,
        });
    }
    let normalized_label = normalize_display_path(Path::new(file_label));
    let mut findings = scan_content(&normalized_label, content, language);
    findings.sort();
    Ok(findings)
}

/// Scans one or more file or directory paths deterministically.
///
/// # Errors
///
/// Returns [`Error`] if any path does not exist, cannot be read, or violates size/depth limits.
pub fn scan_paths(paths: &[PathBuf], filter: LanguageFilter) -> Result<ScanReport, Error> {
    if paths.is_empty() {
        return Err(Error::Usage(
            "at least one path must be provided".to_string(),
        ));
    }

    let mut discovered = Vec::new();
    for root in paths {
        collect_files(root, 0, &mut discovered)?;
    }
    discovered.sort();
    discovered.dedup();

    let mut findings = Vec::new();
    let mut files_scanned = 0;

    for path in discovered {
        let Some(lang) = Language::from_path(&path) else {
            continue;
        };
        if !filter.matches(lang) {
            continue;
        }
        let label = normalize_display_path(&path);
        let metadata = fs::metadata(&path).map_err(|err| Error::Io {
            path: truncate_input(&label),
            reason: truncate_input(&err.to_string()),
        })?;
        let len = usize::try_from(metadata.len()).unwrap_or(usize::MAX);
        if len > MAX_SOURCE_BYTES {
            return Err(Error::InputTooLarge {
                path: truncate_input(&label),
                size: len,
                limit: MAX_SOURCE_BYTES,
            });
        }
        let content = fs::read_to_string(&path).map_err(|err| Error::Io {
            path: truncate_input(&label),
            reason: truncate_input(&err.to_string()),
        })?;
        files_scanned += 1;
        let mut file_findings = scan_source(&label, &content, lang)?;
        findings.append(&mut file_findings);
    }

    findings.sort();
    Ok(ScanReport {
        findings,
        files_scanned,
    })
}

fn collect_files(path: &Path, depth: usize, acc: &mut Vec<PathBuf>) -> Result<(), Error> {
    let label = normalize_display_path(path);
    if depth > MAX_DIRECTORY_DEPTH {
        return Err(Error::DirectoryDepthExceeded {
            path: truncate_input(&label),
            limit: MAX_DIRECTORY_DEPTH,
        });
    }

    let metadata = fs::metadata(path).map_err(|err| Error::Io {
        path: truncate_input(&label),
        reason: truncate_input(&err.to_string()),
    })?;

    if metadata.is_file() {
        if acc.len() >= MAX_SCANNED_FILES {
            return Err(Error::TooManyFiles {
                limit: MAX_SCANNED_FILES,
            });
        }
        acc.push(path.to_path_buf());
        return Ok(());
    }

    if metadata.is_dir() {
        let entries = fs::read_dir(path).map_err(|err| Error::Io {
            path: truncate_input(&label),
            reason: truncate_input(&err.to_string()),
        })?;
        let mut children = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|err| Error::Io {
                path: truncate_input(&label),
                reason: truncate_input(&err.to_string()),
            })?;
            children.push(entry.path());
        }
        children.sort();
        for child in children {
            collect_files(&child, depth + 1, acc)?;
        }
    }
    Ok(())
}

fn normalize_display_path(path: &Path) -> String {
    let raw = path.to_string_lossy().replace('\\', "/");
    raw.strip_prefix("./").unwrap_or(&raw).to_string()
}

fn truncate_input(input: &str) -> String {
    const LIMIT: usize = 120;
    if input.chars().count() <= LIMIT {
        input.to_string()
    } else {
        let mut truncated: String = input.chars().take(LIMIT).collect();
        truncated.push_str("...");
        truncated
    }
}

fn escape_json(raw: &str) -> String {
    let mut escaped = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            c if c.is_control() => {
                let _ = write!(escaped, "\\u{:04x}", c as u32);
            }
            c => escaped.push(c),
        }
    }
    escaped
}
