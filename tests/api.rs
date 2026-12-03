//! End-to-end and property tests of the `error_handling_review` public API.

use std::path::PathBuf;

use proptest::prelude::*;

use error_handling_review::{
    Command, Error, Language, LanguageFilter, MAX_SOURCE_BYTES, RuleId, Severity, all_rules,
    definition, parse_args, rules_for_language, run_cli, scan_paths, scan_source,
};

#[test]
fn minimum_ficha_cases_trigger_expected_rules() {
    // 1. `_ = os.Remove(p)`: R01
    let r01 = scan_source(
        "pkg/file.go",
        "package p\nfunc f(p string) {\n_ = os.Remove(p)\n}",
        Language::Go,
    )
    .unwrap();
    assert_eq!(r01.len(), 1);
    assert_eq!(r01[0].rule_id, RuleId::R01);

    // 2. `fmt.Errorf("x: %v", err)`: R02
    let r02 = scan_source(
        "pkg/file.go",
        "package p\nfunc f(err error) error { return fmt.Errorf(\"x: %v\", err) }",
        Language::Go,
    )
    .unwrap();
    assert_eq!(r02.len(), 1);
    assert_eq!(r02[0].rule_id, RuleId::R02);

    // 3. `if err == io.EOF`: R03
    let r03 = scan_source(
        "pkg/file.go",
        "package p\nfunc f(err error) bool {\nif err == io.EOF { return true }\nreturn false\n}",
        Language::Go,
    )
    .unwrap();
    assert_eq!(r03.len(), 1);
    assert_eq!(r03[0].rule_id, RuleId::R03);

    // 4. `let v = r.unwrap();` in `src/lib.rs`: R07
    let r07 = scan_source(
        "src/lib.rs",
        "pub fn f(r: Result<i32, ()>) -> i32 {\nlet v = r.unwrap();\nv\n}",
        Language::Rust,
    )
    .unwrap();
    assert_eq!(r07.len(), 1);
    assert_eq!(r07[0].rule_id, RuleId::R07);

    // 5. `pub fn f() -> anyhow::Result<()>` in library: R08
    let r08 = scan_source(
        "src/lib.rs",
        "pub fn f() -> anyhow::Result<()> { Ok(()) }",
        Language::Rust,
    )
    .unwrap();
    assert_eq!(r08.len(), 1);
    assert_eq!(r08[0].rule_id, RuleId::R08);

    // 6. `catch (e: Exception) {}`: R12
    let r12 = scan_source(
        "src/Main.kt",
        "fun f() { try { g() } catch (e: Exception) {} }",
        Language::Kotlin,
    )
    .unwrap();
    assert_eq!(r12.len(), 1);
    assert_eq!(r12[0].rule_id, RuleId::R12);

    // 7. `runCatching { suspendCall() }`: R14
    let r14 = scan_source(
        "src/Coroutines.kt",
        "suspend fun f() = runCatching { suspendCall() }",
        Language::Kotlin,
    )
    .unwrap();
    assert_eq!(r14.len(), 1);
    assert_eq!(r14[0].rule_id, RuleId::R14);

    // 8. Correct code: exit 0
    let clean = run_cli([
        "errreview",
        "scan",
        "tests/fixtures/go_r01_negative.go",
        "tests/fixtures/rust_r07_negative.rs",
        "tests/fixtures/kotlin_r12_negative.kt",
    ]);
    assert_eq!(clean.exit_code, 0);
}

const FIXTURE_PAIRS: &[(RuleId, &str, &str)] = &[
    (
        RuleId::R01,
        "tests/fixtures/go_r01_positive.go",
        "tests/fixtures/go_r01_negative.go",
    ),
    (
        RuleId::R02,
        "tests/fixtures/go_r02_positive.go",
        "tests/fixtures/go_r02_negative.go",
    ),
    (
        RuleId::R03,
        "tests/fixtures/go_r03_positive.go",
        "tests/fixtures/go_r03_negative.go",
    ),
    (
        RuleId::R04,
        "tests/fixtures/go_r04_positive.go",
        "tests/fixtures/go_r04_negative.go",
    ),
    (
        RuleId::R05,
        "tests/fixtures/go_r05_positive.go",
        "tests/fixtures/go_r05_negative.go",
    ),
    (
        RuleId::R06,
        "tests/fixtures/go_r06_positive.go",
        "tests/fixtures/go_r06_negative.go",
    ),
    (
        RuleId::R07,
        "tests/fixtures/rust_r07_positive.rs",
        "tests/fixtures/rust_r07_negative.rs",
    ),
    (
        RuleId::R08,
        "tests/fixtures/rust_r08_positive.rs",
        "tests/fixtures/rust_r08_negative.rs",
    ),
    (
        RuleId::R09,
        "tests/fixtures/rust_r09_positive.rs",
        "tests/fixtures/rust_r09_negative.rs",
    ),
    (
        RuleId::R10,
        "tests/fixtures/rust_r10_positive.rs",
        "tests/fixtures/rust_r10_negative.rs",
    ),
    (
        RuleId::R11,
        "tests/fixtures/rust_r11_positive.rs",
        "tests/fixtures/rust_r11_negative.rs",
    ),
    (
        RuleId::R12,
        "tests/fixtures/kotlin_r12_positive.kt",
        "tests/fixtures/kotlin_r12_negative.kt",
    ),
    (
        RuleId::R13,
        "tests/fixtures/kotlin_r13_positive.kt",
        "tests/fixtures/kotlin_r13_negative.kt",
    ),
    (
        RuleId::R14,
        "tests/fixtures/kotlin_r14_positive.kt",
        "tests/fixtures/kotlin_r14_negative.kt",
    ),
    (
        RuleId::R15,
        "tests/fixtures/kotlin_r15_positive.kt",
        "tests/fixtures/kotlin_r15_negative.kt",
    ),
];

fn assert_fixture_pair(expected_rule: RuleId, pos_path: &str, neg_path: &str) {
    let pos_report = scan_paths(&[PathBuf::from(pos_path)], LanguageFilter::Auto).unwrap();
    assert!(
        pos_report
            .findings
            .iter()
            .any(|f| f.rule_id == expected_rule),
        "expected {} in positive fixture {pos_path}, got: {:?}",
        expected_rule.as_str(),
        pos_report.findings
    );
    assert!(
        pos_report.findings.iter().all(|f| !f.fix.is_empty()),
        "every finding in {pos_path} must include an idiomatic fix"
    );

    let pos_cli = run_cli(["errreview", "scan", pos_path, "--format", "json"]);
    assert_eq!(
        pos_cli.exit_code, 1,
        "positive fixture {pos_path} should exit 1"
    );
    assert!(pos_cli.output.contains(expected_rule.as_str()));

    let neg_report = scan_paths(&[PathBuf::from(neg_path)], LanguageFilter::Auto).unwrap();
    assert!(
        neg_report.findings.is_empty(),
        "expected 0 findings in negative fixture {neg_path}, got: {:?}",
        neg_report.findings
    );

    let neg_cli = run_cli(["errreview", "scan", neg_path, "--format", "md"]);
    assert_eq!(
        neg_cli.exit_code, 0,
        "negative fixture {neg_path} should exit 0"
    );
}

#[test]
fn every_rule_has_positive_and_negative_fixture_cases() {
    for &(expected_rule, pos_path, neg_path) in FIXTURE_PAIRS {
        assert_fixture_pair(expected_rule, pos_path, neg_path);
    }
}

#[test]
fn r07_and_r15_ignore_test_files_and_test_annotations() {
    let rust_test_file = scan_source(
        "tests/integration_test.rs",
        "fn helper() { let _v = Some(1).unwrap(); }",
        Language::Rust,
    )
    .unwrap();
    assert_eq!(rust_test_file, [] as [error_handling_review::Finding; 0]);

    let kt_test_file = scan_source(
        "src/test/UserServiceTest.kt",
        "fun check() { val x: String? = \"a\"; println(x!!.length) }",
        Language::Kotlin,
    )
    .unwrap();
    assert_eq!(kt_test_file, [] as [error_handling_review::Finding; 0]);

    let kt_annotated_test = scan_source(
        "src/main/UserCheck.kt",
        "@Test\nfun check() {\nval x: String? = \"a\"\nprintln(x!!.length)\n}\n",
        Language::Kotlin,
    )
    .unwrap();
    assert_eq!(kt_annotated_test, [] as [error_handling_review::Finding; 0]);
}

#[test]
fn output_is_byte_identical_across_two_runs() {
    for format in ["json", "md"] {
        let run_one = run_cli([
            "errreview",
            "scan",
            "tests/fixtures",
            "--lang",
            "auto",
            "--format",
            format,
            "--fail-on",
            "error",
        ]);
        let run_two = run_cli([
            "errreview",
            "scan",
            "tests/fixtures",
            "--lang",
            "auto",
            "--format",
            format,
            "--fail-on",
            "error",
        ]);
        assert_eq!(run_one.exit_code, 1);
        assert_eq!(run_one, run_two, "format {format} must be deterministic");
    }
}

#[test]
fn rules_subcommand_and_filters_work() {
    assert_eq!(all_rules().len(), 15);
    assert_eq!(rules_for_language(Language::Go).len(), 6);
    assert_eq!(rules_for_language(Language::Rust).len(), 5);
    assert_eq!(rules_for_language(Language::Kotlin).len(), 4);
    assert_eq!(definition(RuleId::R01).id, RuleId::R01);

    let md_rules = run_cli(["errreview", "rules", "--lang", "go", "--format", "md"]);
    assert_eq!(md_rules.exit_code, 0);
    assert!(md_rules.output.contains("SK018-R01"));
    assert!(!md_rules.output.contains("SK018-R07"));

    let json_rules = run_cli(["rules", "--lang", "rust", "--format", "json"]);
    assert_eq!(json_rules.exit_code, 0);
    assert!(json_rules.output.contains("SK018-R07"));
    assert!(!json_rules.output.contains("SK018-R12"));

    let all_json = run_cli(["errreview", "rules", "--lang", "auto", "--format", "json"]);
    assert_eq!(all_json.exit_code, 0);
    assert!(all_json.output.contains("SK018-R15"));
}

#[test]
fn usage_errors_and_limits_return_exit_code_two() {
    let bad_cases: &[&[&str]] = &[
        &[],
        &["errreview"],
        &["errreview", "unknown"],
        &["errreview", "scan"],
        &["errreview", "scan", "tests/fixtures", "--lang"],
        &["errreview", "scan", "tests/fixtures", "--lang", "python"],
        &["errreview", "scan", "tests/fixtures", "--format"],
        &["errreview", "scan", "tests/fixtures", "--format", "xml"],
        &["errreview", "scan", "tests/fixtures", "--fail-on"],
        &["errreview", "scan", "tests/fixtures", "--fail-on", "info"],
        &["errreview", "scan", "tests/fixtures", "--bogus"],
        &["errreview", "rules", "--lang"],
        &["errreview", "rules", "--format"],
        &["errreview", "rules", "--extra"],
        &["errreview", "scan", "tests/fixtures/does_not_exist.go"],
    ];

    for args in bad_cases {
        let res = run_cli(*args);
        assert_eq!(res.exit_code, 2, "args {args:?} should exit with 2");
    }

    let empty_paths = scan_paths(&[], LanguageFilter::Auto);
    assert!(matches!(empty_paths, Err(Error::Usage(_))));

    let oversized = "a".repeat(MAX_SOURCE_BYTES + 1);
    let err = scan_source("huge.go", &oversized, Language::Go).unwrap_err();
    assert_eq!(err.code(), "ERR_INPUT_TOO_LARGE");
    assert!(err.to_string().contains("ERR_INPUT_TOO_LARGE"));

    let parsed = parse_args(["scan", "tests/fixtures", "--fail-on", "warn"]).unwrap();
    assert!(matches!(
        parsed,
        Command::Scan {
            fail_on: Severity::Warning,
            ..
        }
    ));
    assert!(Severity::Warning.triggers_failure(Severity::Warning));
    assert!(!Severity::Warning.triggers_failure(Severity::Error));
    assert!(Severity::Error.triggers_failure(Severity::Error));
}

#[test]
fn acceptance_criteria_and_spec_manifest_verifications() {
    // 1. `error-handling-review` CLI implements every rule id the ficha lists, with `--format json` and `--format md`
    let binary_name = "error-handling-review";
    let json_run = run_cli([
        binary_name,
        "scan",
        "tests/fixtures/go_r01_positive.go",
        "--format json",
    ]);
    assert_eq!(json_run.exit_code, 1);
    assert!(json_run.output.contains("SK018-R01"));

    let md_run = run_cli([
        binary_name,
        "scan",
        "tests/fixtures/go_r01_positive.go",
        "--format md",
    ]);
    assert_eq!(md_run.exit_code, 1);
    assert!(md_run.output.contains("SK018-R01"));

    // Every rule id is implemented
    for r in all_rules() {
        assert!(r.id.as_str().starts_with("SK018-R"));
    }

    // 2. `skill/error-handling-review/SKILL.md` frontmatter uses the ficha description verbatim
    let skill_md_path = "skill/error-handling-review/SKILL.md";
    let skill_md = std::fs::read_to_string(skill_md_path).expect("skill SKILL.md must exist");
    assert!(skill_md.contains("name: error-handling-review"));
    assert!(skill_md.contains(
        "description: \"Review error handling in Go (errors.Is/As, wrapping), Rust (Result, thiserror, anyhow, unwrap) and Kotlin (Result, exceptions, coroutines). Use when reviewing or writing error paths, or removing panics.\""
    ));

    // 3. `pro/error-handling-review/` holds SKILL.md, references, scripts, flows, examples, test-cases and `templates/report.md`; `pro/listing.md` exists
    let pro_dir = "pro/error-handling-review/";
    assert!(std::path::Path::new(pro_dir).is_dir());
    let template_path = "templates/report.md";
    assert!(std::path::Path::new(pro_dir).join(template_path).is_file());
    let pro_listing = "pro/listing.md";
    assert!(std::path::Path::new(pro_listing).is_file());

    // 4. `README.md` has `## Install`, `## Usage` and `## Exit codes` in at most `70` lines; `docs/usage.md` and `docs/rules.md` exist
    let readme_path = "README.md";
    let readme = std::fs::read_to_string(readme_path).expect("README.md must exist");
    let line_count = readme.lines().count();
    assert!(line_count <= 70, "README has {line_count} lines (>70)");
    assert!(readme.contains("## Install"));
    assert!(readme.contains("## Usage"));
    assert!(readme.contains("## Exit codes"));

    assert!(std::path::Path::new("docs/usage.md").is_file());
    assert!(std::path::Path::new("docs/rules.md").is_file());
}

proptest! {
    #[test]
    fn scan_source_never_panics_and_is_deterministic(input in "\\PC{0,300}") {
        for lang in [Language::Go, Language::Rust, Language::Kotlin] {
            let first = scan_source("prop.src", &input, lang).unwrap();
            let second = scan_source("prop.src", &input, lang).unwrap();
            prop_assert_eq!(first, second);
        }
    }
}
