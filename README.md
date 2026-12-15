# Apply guarded semantic rename spans

Apply a rename to preselected source ranges after confirming every range still contains the expected identifier. Stale, overlapping and non-UTF-8-boundary spans are rejected.

## Input

Pass the old name, new name and path to the source file. Supply one `START END` byte range per stdin row. Patched source is written to stdout.

## Run

```sh
cargo run --locked -- amount total examples/sample.atto < examples/input.txt
```

Expected stdout:

```text
val total = total;
```

Run the tests with `cargo test --locked`.

## Current scope

A caller supplies the resolved occurrences. Index-driven cross-file selection, collision analysis and edits to disk are future work.

## Input limits

File inputs must be regular files and are limited to 1 MiB per file. Standard input is limited to 1 MiB.

Identifiers are limited to 256 bytes and output to 4 MiB.


<!-- atto-cli-bootstrap:begin -->

## AttoLang CLI component

AttoLang verified source refactoring CLI.

### Responsibilities

Perform semantics-preserving transformations with validation.

### Command-line interface

Target launcher interface:

```bash
atto refactor --help
```

Command availability depends on implementation,
launcher registration and release qualification.

### Architecture requirements

- All user-facing executables must be written in Rust.
- Use flags-2-env for command-line argument parsing.
- Maintain a versioned .cli-flags.toml.
- Use atto-cli-core.rs for shared CLI infrastructure.
- Support independent installation and versioning.
- Support delegation from the canonical atto launcher.
- Preserve argument ordering, boundaries and exit codes.
- Do not require Python for CLI execution.
- Preserve explicit error handling.
- Reject unsupported operations instead of silently succeeding.

### Installation and distribution

Qualified components should support:

- Atto managed component catalogs.
- Versioned HTTPS release archives.
- Homebrew, where an approved package exists.
- Local Rust source builds.

Installation instructions must distinguish available
release channels from planned distribution methods.

### Testing and conformance

Maintain appropriate:

- Rust unit tests.
- Integration tests.
- CLI argument parsing tests.
- Positive and negative acceptance tests.
- Property-based tests.
- Direct executable conformance tests.
- Launcher-mediated conformance tests.
- Cross-backend equivalence tests.
- Formal models and verification where applicable.

Tests must distinguish:

- PASSED
- FAILED
- UNSUPPORTED
- NOT_EXECUTED
- INCONCLUSIVE

A source-only check, skipped test or zero-step CI
workflow does not establish executable conformance.

### Repository metadata

| Property | Desired value |
| --- | --- |
| Repository | atto-lang/atto-refactor.rs |
| Language | Rust |
| Category | semantic-analysis |
| Homepage | https://atto-lang.github.io |
| Topics | atto-lang, rust, cli, developer-tools, semantic-analysis |

### Related repositories

- [AttoLang](https://github.com/atto-lang)
- [atto-cli](https://github.com/atto-lang/atto-cli)
- [atto-cli-core.rs](https://github.com/atto-lang/atto-cli-core.rs)
- [atto-spec](https://github.com/atto-lang/atto-spec)
- [atto-cli-spec.md](https://github.com/atto-lang/atto-cli-spec.md)
- [atto-cli-conformance](https://github.com/atto-lang/atto-cli-conformance)
- [atto-platform-conformance](https://github.com/atto-lang/atto-platform-conformance)
- [atto-tooling-conformance](https://github.com/atto-lang/atto-tooling-conformance)
- [atto-formal-verification](https://github.com/atto-lang/atto-formal-verification)
- [flags-2-env](https://github.com/flags-2-env/flags-2-env)

### Implementation status

Consult the repository implementation, exact-commit
test evidence and qualified release catalog.

This documentation does not independently establish
feature availability or backend parity.

<!-- atto-cli-bootstrap:end -->
