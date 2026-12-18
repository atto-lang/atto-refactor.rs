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

## AI implementation handoff (proposed, not verified)

### Architectural purpose

Own guarded source transformations; semantic symbol resolution belongs to the compiler/index rather than text matching.

### Module boundaries

Current inspected entry point: `src/main.rs`, with `input` module and unit tests. `Cargo.toml` defines the package. Preserve existing examples and CLI behavior. Proposed files (create only after inspecting current tree): spans.rs: UTF-8 byte ranges; edits.rs: validation and deterministic application; rename.rs: proposed symbol-aware planner; transaction.rs: proposed atomic multi-file application; tests/fixtures/: scope and stale edits.

### Dependencies and integration contracts

atto-index.rs supplies stable symbols and exact source digests; atto-spec owns syntax; atto-lsp.rs handles editor protocol and coordinate conversion; compilers validate transformed source. Pin schema versions and source revisions; reject missing or incompatible inputs rather than silently translating semantics. Backend support must be recorded per target, not inferred from a host-only test.

### Implementation phases

- [ ] Preserve stdout-only guarded rewrite and resource limits.
- [ ] Introduce source-versioned edit plans and stable ordering.
- [ ] Resolve cross-file references and reject collisions/shadowing using compiler/index evidence.
- [ ] Implement dry-run and atomic or recoverable multi-file application.
- [ ] Validate parse/type/ownership equivalence and cross-backend diagnostics.

### Acceptance and verification

Reject stale/overlapping/non-boundary ranges, malformed identifiers and resource excess. Exhaustively test small edit sequences for order independence and non-overlapping preservation, include shadowing and UTF-8 negative fixtures. Never claim semantic rename solely from matched text.

Run `cargo fmt --check`, `cargo test --locked`, and `cargo clippy --locked --all-targets -- -D warnings` where supported; execute documented examples and assert stdout, stderr and exit status. Record toolchain, exact head/tree SHA, commands, actual steps, results, fixture counts and negative controls. These commands are proposed gates, not an executed receipt. Distinguish bounded models, solver proofs, unit tests and actual generated guest execution.

### Agent instructions

Read [organization AGENTS.md](https://github.com/atto-lang/.github/blob/main/AGENTS.md) and local instructions first. Inspect main, existing PRs, issues and relevant legacy work. Update existing candidates rather than duplicate changes; resolve conflicts semantically and requalify changed trees. Start each implementation slice with a failing regression and a scoped draft PR. Use [atto-spec](https://github.com/atto-lang/atto-spec), [compiler parity](https://github.com/atto-lang/atto-compilers-parity-testing) and [platform conformance](https://github.com/atto-lang/atto-platform-conformance) contracts; distinguish Java, Rust, LLVM, .NET, Cranelift, Wasm, JS, Forge and Wasmtime support where applicable. Zero-step CI is NOT_EXECUTED. Alternate private CI requires independently approved exact source/destination transfer, verified tree identity and no cross-org credentials. Preserve all review gates. At handoff record status, blockers and the next smallest testable slice.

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
