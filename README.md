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
