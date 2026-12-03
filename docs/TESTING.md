# Testing Strategy

## Test Tiers

- **Unit and API tests (`tests/api.rs`)**:
  - Verifies basic rule triggers (`minimum_ficha_cases_trigger_expected_rules`).
  - Validates positive and negative fixtures for every rule ID (`SK018-R01` through `SK018-R15`).
  - Ensures determinism: output must be byte-identical across multiple identical runs.
  - Validates error handling for usage errors and oversized files (Exit code 2).
- **Exclusion Verification**:
  - Tests that `SK018-R07` (Rust unwrap) and `SK018-R15` (Kotlin !!) ignore test files and test-annotated code blocks.
- **Documentation Tests**:
  - Executes usage examples from `README.md` and doc comments in `src/lib.rs` to ensure public API stability.
