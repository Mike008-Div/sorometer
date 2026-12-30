# Module: devx

Label: `module:devx`

CI, the docs site, the example contracts and contributor tooling.

| Path | What it holds |
|---|---|
| `.github/workflows/ci.yml` | fmt, clippy and tests; test coverage; example contracts built and profiled through the action; docs site build |
| `.github/workflows/release.yml` | Release binaries for five targets and `SHA256SUMS`, and the crates published to crates.io, on a `v*` tag; a dry run of the builds on pull requests that change it |
| `.github/workflows/security.yml` | `cargo audit` for the workspace and the examples |
| `.github/workflows/malware-guard.yml`, `.github/scripts/malware-guard.sh` | Read-only scan of every pull request for known malware indicators |
| `.github/workflows/cost-history.yml`, `.github/scripts/cost-history.py`, `.github/pages/cost-history/` | Cost history of the examples on `gh-pages`, charted per call over commits to `main` |
| `.github/workflows/fuzz.yml`, `fuzz/` | Fuzz targets for the parsers, run weekly |
| `.github/workflows/labeler.yml`, `.github/labeler.yml` | `module:*` labels on PRs |
| `.github/workflows/issue-module-label.yml` | `module:*` label from the issue form's Module dropdown |
| `examples/` | `counter`, `notes` and `vault` (cross-contract calls into a token) contracts, `sorometer.toml` and `budget.toml` |
| `book.toml`, `docs/` | The documentation site (mdBook) |

## Test coverage

The `Test coverage` job in CI runs the tests with [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov). The job summary has a table with the coverage of each file, and the `coverage-lcov` artifact has every line. It only reports: there is no minimum to reach. To run it locally:

```bash
rustup component add llvm-tools
cargo install --locked cargo-llvm-cov
cargo llvm-cov --workspace           # the table
cargo llvm-cov --workspace --open    # every line, in the browser
```

## Cut a release

1. Set the new `version` under `[workspace.package]` in `Cargo.toml` (and the matching `version` of the path dependencies), then run `cargo check` to update `Cargo.lock`.
2. Move the `Unreleased` entries in `CHANGELOG.md` under the new version and date.
3. Merge that to `main`, then tag it and push the tag:

```bash
git tag v0.2.0
git push origin v0.2.0
```

The release workflow refuses a tag that does not match the version in `Cargo.toml`.

### crates.io

The same tag publishes `sorometer-report`, `sorometer-core` and `sorometer-cli` to crates.io, in that order, since each depends on the one before. CI runs `cargo package --workspace --locked` on every pull request, so a crate that would not package fails there rather than on the tag.

Publishing needs a crates.io API token with the `publish-update` scope (and `publish-new` for the first release) saved as the `CARGO_REGISTRY_TOKEN` repository secret. Without it the job stops with an error and the GitHub release is unaffected. A crates.io version can never be replaced, only yanked, so check the version before tagging. If the job fails part way (a network error, a crates.io outage), re-run it: versions already on crates.io are skipped.

To check a release locally before tagging:

```bash
cargo package --workspace --locked
cargo publish --workspace --locked --dry-run
```

## Fuzz the parsers

`fuzz/` has a [cargo-fuzz](https://rust-fuzz.github.io/book/cargo-fuzz.html) target for each parser that reads input from users: `parse_arg`, `scenario` and `budget`. The weekly workflow runs each for five minutes. To run one locally, on Linux or macOS (on Windows, use WSL or the dev container):

```bash
rustup toolchain install nightly
cargo install --locked cargo-fuzz
mkdir -p fuzz/corpus/scenario
cargo +nightly fuzz run scenario fuzz/corpus/scenario fuzz/seeds/scenario -- -max_total_time=60
```

Inputs that reach new code are saved in `fuzz/corpus/`, which git ignores. `fuzz/seeds/` holds the committed examples to start from; add one there for a new key or argument type.

A crash is saved in `fuzz/artifacts/`, or in the `crash-*` artifact of the workflow run. Repeat it with `cargo +nightly fuzz run scenario <file>`, fix the parser, and add the input to its tests.

## Build the docs site

```bash
mdbook build    # output in target/book
```
