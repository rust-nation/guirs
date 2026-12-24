---
name: run-tests
description: Builds the project, runs the tests and the linter, and reports the result. Use it after changing code, before a commit or a PR, or when something must be shown to work.
---

# run-tests

<!-- archeology-doc:begin skill -->
Commands detected in the project manifests:

- build: `cargo build --workspace`
- test: `cargo test --workspace`
- lint: `cargo clippy --workspace --all-targets -- -D warnings`

Build first, then the tests and finally the linter. If the build fails, stop and fix it before going on.

- Keep the exit code. If you filter the output through a pipe, use `set -o pipefail` so that a failure does not look like a success.
- Report the commands you ran and the total, passed and failed tests. A command you could not run is reported as unverified, not as passed.
- If a test fails, quote the file and line of the failure instead of summarizing it.
<!-- archeology-doc:end skill -->
