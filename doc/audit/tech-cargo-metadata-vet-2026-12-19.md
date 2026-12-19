# cargo_metadata for the Rust cli-fy: technology vet (2026-12-19)

Not final and not approved.
This report recommends keeping the owner's choice,
`cargo_metadata` 0.23.1,
and adopts nothing (rule `SGO`).
Only the project declares the work complete.

## Status and what is open

- Status:
  complete as a scoped vet of the owner's chosen dependency;
  no hard gate failed.
- Lifecycle phase:
  hard-gate confirmed and validated,
  not scored,
  because this report vets one dependency the owner already chose in
  [`doc/decision/fs-id-gets-a-command-of-its-own-and-rust-gets-a-cli-fy.md`](../decision/fs-id-gets-a-command-of-its-own-and-rust-gets-a-cli-fy.md),
  answer 13,
  and performs no full alternative discovery or ranking.
- What was done:
  read the crate's published source and upstream repository at tag `0.23.1`,
  checked its license,
  provenance,
  dependency surface,
  maintenance records and security search,
  ran its upstream CI-equivalent commands on the Linux toolchain,
  and tested the repository's catalog workflow.
- What is open:
  the catalog entry could not be committed by this run alone.
  `rust-catalog.toml` has `catalogPrune = true`,
  and `file-enforcer write` removes a `[catalog]` entry that no crate uses.
  `package/fy/cli-rust` is built by another run and no crate on this branch declares `cargo_metadata`,
  so the entry belongs in the change that adds that declaration.
  The two failed upstream assertions against Cargo 1.102.0-nightly are diagnosed below;
  they are test expectations that predate current Cargo output,
  not failures of the consumed path.

## Report metadata

- Subject:
  `cargo_metadata` 0.23.1,
  default features (no `builder` and no `unstable`).
- Scope:
  the metadata reader for the Rust cli-fy (`package/fy/cli-rust`) described by answer 13:
  the library target name of a crate,
  its dependencies to see whether Tokio is among them,
  and its target folder.
- Started and last updated:
  2026-12-19.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  dated 2026-12-15T09:50:59-05:00,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
  The `.claude/skills/choosing-technology/SKILL.md` copy is byte-identical:
  `diff` printed nothing and both files hash to that value.
- Compatibility fingerprint:
  `ae647f94d910b23f32e2839edf8506b94d8207891c05b18aa979381a5afd6793`.
  Input:

```json
{
  "schemaVersion": 1,
  "subject": "cargo_metadata",
  "decisionScope": "Vet the cargo_metadata crate for the Rust cli-fy (package/fy/cli-rust): read the library target name, the dependencies to see whether Tokio is among them, and the target folder, for answer 13 of doc/decision/fs-id-gets-a-command-of-its-own-and-rust-gets-a-cli-fy.md",
  "hardConstraints": [
    "H1 license compatible with LGPL-3.0-or-later, the repository license",
    "H2 source inspectable and mapped to the published crate checksum",
    "H3 pure Rust in the consumed path with no unsafe, build script, native, Wasm or prebuilt artifact",
    "H4 reads cargo metadata output for a repository crate: library target name, dependencies including whether Tokio is among them, and target folder",
    "H5 builds on the repository's Linux x86_64 nightly toolchain",
    "H6 accepted by the rust-catalog release-age and trust policies"
  ],
  "deployment": {
    "architecture": "x86_64-unknown-linux-gnu",
    "os": "Linux",
    "toolchain": "nightly-2026-12-08, cargo 1.102.0-nightly 7eba9fe95 2026-12-11"
  },
  "trustBoundary": "local developer tool reading cargo metadata JSON produced by cargo from repository manifests; no credentials, network or privileged execution in the consumed crate path",
  "incumbent": null,
  "baseCategories": [
    "inspectable open-source local technology"
  ],
  "overlays": []
}
```

The fingerprint is the SHA-256 of the RFC 8785 canonical JSON of that input.
All strings are ASCII and the arrays are already in sorted order.
- Active audit owner:
  this Pi run,
  in worktree `.claude/worktrees/pi-vet-cargo-metadata` on branch `chore/rust-catalog-add-cargo-metadata`.
  No second agent wrote this report.
- Prior compatible report:
  none.
  No file under `doc/audit/` carries this subject slug.
  `doc/audit/depot-rust-coverage-2026-10-18.evidence.json` mentions `cargo_metadata`
  only in a recorded build-output path,
  not as a vet report.
- Report write:
  the skill's create-new lock under `${HOME}/temp/agent/technology-vet-locks/`
  was created for this report path and released after the create-new write.

## Context and hard constraints

The owner answered question 13 on 2026-12-19 with "Add cargo_metadata + rustdoc-types",
over catalog crates only,
for the Rust cli-fy's typed metadata reading
([`doc/decision/fs-id-gets-a-command-of-its-own-and-rust-gets-a-cli-fy.md`](../decision/fs-id-gets-a-command-of-its-own-and-rust-gets-a-cli-fy.md),
answer 13).
This run vets only `cargo_metadata`;
`rustdoc-types` is a separate crate and is not part of this vet.

Hard constraints:

- H1:
  the license is compatible with `LGPL-3.0-or-later`,
  the repository's license (`rust-catalog.toml` and `package/linter/monochromatic-lint/Cargo.toml:6`).
- H2:
  the source is inspectable and maps to the published crate checksum.
- H3:
  the consumed path is pure Rust with no `unsafe`,
  build script,
  native,
  Wasm or prebuilt artifact.
- H4:
  it reads `cargo metadata` output for a repository crate:
  the library target name,
  the dependencies (to see whether Tokio is among them) and the target folder.
- H5:
  it builds on the repository's Linux x86_64 nightly toolchain.
- H6:
  the release is accepted by the catalog's `minimumReleaseAge` and `trustPolicy` rules
  ([`doc/decision/rust-dependency-catalog.md`](../decision/rust-dependency-catalog.md),
  "Catalog file" and "Update and tightening").

Base category:
inspectable open-source local technology.

Overlays:

- Incumbent dependency replacement:
  not applicable;
  no crate owns the cli-fy metadata reader yet (`incumbent: null`).
- High-trust execution in an agent,
  plugin,
  hook,
  CI runner,
  or credential boundary:
  not applicable;
  the consumed library reads `cargo metadata` output for a local developer tool,
  handles no credentials,
  opens no network connection and runs no privileged operation.
- Native,
  Wasm,
  prebuilt binary or generated-code boundary:
  not applicable;
  no such artifact exists in the consumed path.
- Sensitive data,
  privacy,
  compliance,
  residency,
  retention or geography:
  not applicable;
  the input is Cargo manifest metadata.
- Multi-platform or browser-baseline claim:
  not applicable here;
  this run validates Linux x86_64,
  and Windows and macOS are out of scope for this run.
- Managed service and SaaS gates:
  not applicable;
  no hosted component is proposed.

## Discovery and candidate ledger

This is a scoped vet of the owner's pick,
like the `miniz_oxide` report,
not a ranked comparison.
No broad registry search or saturation claim was run.
The sources used were the owner's decision record,
crates.io API,
GitHub API,
the published crate archive and the upstream repository clone.

### `cargo_metadata` 0.23.1

- Discovery source:
  owner's pick,
  answer 13 of the decision record,
  and the repository lockfile already holding 0.23.1 transitively
  (`package/linter/monochromatic-lint/Cargo.lock:169-183`).
- Base category:
  inspectable open-source local technology.
- Screening:
  pass;
  MIT license,
  inspectable Rust source,
  no native code or build script,
  pure Rust dependencies,
  published on crates.io.
- Result:
  hard-gate confirmed and validated.

### Local types over existing catalog crates

- Discovery source:
  option 1 of question 13 in
  [`doc/planning/rust-cli-fy-calls-any-crate-function-design.md`](../planning/rust-cli-fy-calls-any-crate-function-design.md),
  question 13.
- Screening:
  not vetted here;
  it adds no new dependency but requires local structure code for metadata and rustdoc fields.
- Result:
  owner did not choose it;
  this report does not rank it.

### Standard library and `serde_json` only

- Discovery source:
  option 3 of question 13 in the same design.
- Screening:
  not vetted here;
  it needs hand-written platform and file-lock code.
- Result:
  owner did not choose it;
  this report does not rank it.

## Evidence records

All accessed 2026-12-19.
Labels say what each claim rests on:
registry metadata,
source read,
or real invocation.
No stand-in string or fixture was used for a behaviour claim.

### Version, provenance and artifact

- Registry metadata:
  crates.io API reports `cargo_metadata` newest stable and maximum version 0.23.1,
  published 2025-11-12T16:08:46Z,
  not yanked,
  license `MIT`,
  crate size 30,497 bytes,
  repository `https://github.com/oli-obk/cargo_metadata`,
  publisher `oli-obk`;
  checksum `ef987d17b0a113becdd19d3d0022d04d7ef41f9efe4f3fb63ac44ba61df3ade9`.
- Real invocation:
  the downloaded `.crate` archive from crates.io has SHA-256
  `ef987d17b0a113becdd19d3d0022d04d7ef41f9efe4f3fb63ac44ba61df3ade9`,
  equal to the crates.io checksum and to the locked checksum in `package/linter/monochromatic-lint/Cargo.lock:172`.
- Source read:
  the published crate's `.cargo_vcs_info.json` records commit `c08e66cdf534313085ef810ce6f2e0df8a83fc50`;
  the upstream tag `0.23.1` points to that commit
  (GitHub API tags and releases).
- Real invocation:
  a shallow clone of `oli-obk/cargo_metadata` at tag `0.23.1` has HEAD `c08e66cdf534313085ef810ce6f2e0df8a83fc50`.
  `cmp` found the upstream `Cargo.toml` and published `Cargo.toml.orig` equal;
  `cmp` found the two `LICENSE-MIT` files equal;
  `diff --recursive` over `src/` printed nothing.
  The only differences between the upstream tag tree and the published registry copy are
  generated packaging files (`Cargo.lock`,
  `Cargo.toml`,
  `Cargo.toml.orig`,
  `.cargo_vcs_info.json`,
  `.cargo-ok`) and the fixture folders `tests/all` and `tests/basic_workspace`,
  which crates.io packaging omits.
- Status:
  pass.
  The production source matches the upstream tag and the checksum matches.

### License and dependency licensing

- Source read:
  the crate ships `LICENSE-MIT`,
  the MIT license text,
  and its manifest declares `license = "MIT"`.
- Real invocation and registry metadata:
  the resolved set for the default-feature build in the fresh test lock is 17 packages including `cargo_metadata`:
  `camino` 1.2.6 `MIT OR Apache-2.0`,
  `cargo-platform` 0.3.3 `MIT OR Apache-2.0`,
  `semver` 1.0.28 `MIT OR Apache-2.0`,
  `serde`/`serde_core`/`serde_derive` 1.0.230 `MIT OR Apache-2.0`,
  `serde_json` 1.0.157 `MIT OR Apache-2.0`,
  `thiserror`/`thiserror-impl` 2.0.21 `MIT OR Apache-2.0`,
  `itoa` 1.0.19 `MIT OR Apache-2.0`,
  `memchr` 2.8.4 `Unlicense OR MIT`,
  `zmij` 1.0.23 `MIT`,
  `proc-macro2` 1.0.107 `MIT OR Apache-2.0`,
  `quote` 1.0.47 `MIT OR Apache-2.0`,
  `syn` 3.0.10 `MIT OR Apache-2.0`,
  `unicode-ident` 1.0.27 `(MIT OR Apache-2.0) AND Unicode-3.0`.
  All are permissive and compatible with `LGPL-3.0-or-later`.
- Status:
  pass.

### Dependency surface, lifecycle and native boundary

- Source read:
  the published manifest has `build = false`,
  no `links`,
  no build script,
  and features `default = []`,
  `builder = ["derive_builder"]`,
  `unstable = []`.
  The optional `derive_builder` dependency is not enabled by the default features this run uses.
- Source read:
  `src/` contains no `unsafe` token;
  `rg` found no fuzz,
  mutation,
  proptest or quickcheck files in the upstream clone.
- Source read:
  direct runtime dependencies are `camino` (with `serde1`),
  `cargo-platform`,
  `semver` (with `serde`),
  `serde` (with `derive`),
  `serde_json` (with `unbounded_depth`),
  and `thiserror`.
  `serde_json`'s `unbounded_depth` feature only exposes the recursion-limit switch;
  it does not itself disable the limit.
  The two proc-macro crates in the closure are `serde_derive` and `thiserror-impl`;
  no same-author packages extend the surface.
- Real invocation:
  the fresh default-feature test lock resolves 17 packages including the crate;
  the optional `builder` feature adds `derive_builder` and its macro dependencies,
  which are not built in the consumed default path.
- Status:
  pass.

### Production source read

Read all six production files of 0.23.1:
`src/lib.rs` (1,330 lines),
`src/dependency.rs` (87),
`src/diagnostic.rs` (160),
`src/errors.rs` (52),
`src/libtest.rs` (165,
behind `unstable`),
and `src/messages.rs` (297).

- Source read:
  `MetadataCommand::cargo_command` (`src/lib.rs:1179-1219`) chooses `cargo_path`,
  else `$CARGO`,
  else `cargo`,
  and builds `cargo metadata --format-version 1` with direct argument vectors,
  optional `--no-deps`,
  feature flags,
  `--manifest-path`,
  `other_options`,
  and environment overrides.
  No shell is invoked.
- Source read:
  `MetadataCommand::exec` (`src/lib.rs:1229-1245`) runs the command with `Command::output()`,
  returns `Error::CargoMetadata { stderr }` when the exit status is not success,
  converts stdout and stderr as UTF-8,
  finds the first stdout line starting with `{`,
  and parses it with `MetadataCommand::parse`.
- Source read:
  `MetadataCommand::parse` (`src/lib.rs:1223-1226`) uses `serde_json::from_str` without disabling the recursion limit.
  `MessageIter` (`src/messages.rs:280`) does disable that limit for `Message::parse_stream`,
  which is only the `cargo --message-format=json` stream parser and is not used by
  `MetadataCommand` for reading metadata.
- Source read:
  `Error` (`src/errors.rs`) covers Cargo stderr,
  I/O,
  stdout and stderr UTF-8,
  JSON deserialization and missing JSON.
  `Metadata` indexing panics only for an unknown `PackageId` or node id
  (`src/lib.rs:338` and `src/lib.rs:411`);
  the planned consumer reads packages,
  targets,
  dependencies and `target_directory` from parsed data and needs no panic path.
- Source read:
  the library does no filesystem or network I/O itself;
  its only process boundary is the `cargo` command above.
- Status:
  pass for the consumed path.

### Tests and continuous integration

- Source read:
  `.github/workflows/main.yml` runs `rustfmt --check`,
  `cargo clippy --all-features -- -Dwarnings`,
  and a test matrix for stable,
  beta,
  nightly and 1.86.0 that runs `cargo build` and `cargo test` with default features and `--no-default-features`,
  and the all-features test suite (including `unstable` on nightly,
  all except `unstable` elsewhere).
  `.github/workflows/release.yml` is a manual release workflow using semver checks,
  `cargo publish`,
  tagging and a GitHub release;
  it was not run.
- Real invocation:
  runs were made in the scratch clone at commit `c08e66cdf534313085ef810ce6f2e0df8a83fc50` on Linux x86_64,
  toolchain `nightly-2026-12-08` (cargo 1.102.0-nightly 7eba9fe95 2026-12-11,
  rustc 1.102.0-nightly 781473635 2026-12-17),
  each in a `systemd-run --user --scope --slice=agent-work.slice` with `CPUQuota=200%`,
  `MemoryMax=2G`,
  `TasksMax=1024`,
  `IOWeight=10`,
  and cargo offline mode after one fixture fetch:
  - `cargo fetch --manifest-path tests/all/Cargo.toml` downloaded `bitflags` 1.0.4,
    exit 0.
  - `cargo test --offline --no-fail-fast`:
    unit 2 passed;
    `tests/selftest.rs` 6 passed and 2 failed (`build_dir`,
    `error1`);
    `tests/test_samples.rs` 13 passed;
    doctests 10 passed;
    exit 101 from the two selftest failures.
  - `cargo test --offline --all-features --no-fail-fast`:
    unit 3 passed (including `libtest::deser`);
    `tests/selftest.rs` the same 6 passed and 2 failed;
    `tests/test_samples.rs` 13 passed;
    doctests 12 passed;
    exit 101 from the two selftest failures.
  - `cargo clippy --offline --all-features -- -Dwarnings`:
    exit 0.
  - `cargo fmt -- --check`:
    exit 0.
- Real invocation,
  diagnosis of the two failures:
  - `error1` (`tests/selftest.rs:85-96`) expects Cargo's old message
    `error: the manifest-path must be a path to a Cargo.toml file`
    or that text with the path.
    Current Cargo 1.102.0-nightly prints `error: manifest path \`foo\` does not exist` (exit 101)
    for `cargo metadata --format-version 1 --manifest-path foo`,
    and `error2` in the same file passes with the current Cargo message.
    Upstream commit `4550e6d301282840f6db4e27416a8b36339f6e9c`
    (2026-04-05) is titled with the words `fix` and `add new cargo error message on tests`,
    confirming this is stale test text in 0.23.1.
  - `build_dir` (`tests/selftest.rs:200-214`) expects `metadata.build_directory` to end with `cargo_metadata/target`.
    Current Cargo reports `build_directory` `/home/user/.cargo/build/f3/add4bd8f89c8b6`
    while `target_directory` is
    `/home/user/temp/agent/pi-vet-cargo_metadata-scratch/upstream-cargo_metadata-2026-12-19/target`.
    Both values are Cargo's own fields from a real `cargo metadata` invocation;
    the library passes them through unchanged,
    and the assertion assumes an older Cargo build-directory default.
  - Both failures are in test expectations against current Cargo output,
    outside the parsed fields the cli-fy consumes,
    and not a failure of the crate's command,
    error-wrapping,
    serialization or parsing path.
  The whole output of the failed default run is in `keep/upstream-cargo-tests-default-after-bitflags.log`;
  the failed all-features run is in `keep/upstream-cargo-tests-all-features-no-fail-fast.log`;
  the first run before the fixture fetch is in `keep/upstream-cargo-tests-0.23.1.log`;
  the run before the fixture was fetched is in `keep/upstream-cargo-tests-default-no-fail-fast.log`.
- Not run:
  stable,
  beta and 1.86.0 matrix rows,
  Windows and macOS,
  the manual release workflow,
  and the absent fuzzing,
  mutation and property suites.
  This run validates Linux x86_64,
  which is the required platform here;
  Windows and macOS are out of scope for this run.
- Status:
  pass for the consumed surface,
  with the two recorded Cargo-version test drifts.

### Consumer boundary

- Real invocation:
  the upstream tests exercise the planned `MetadataCommand` use against real Cargo metadata:
  `metadata` reads package and target records including the library target name and `kind`/`crate_types`,
  `metadata_deps` reads package dependencies,
  `all_the_fields` reads dependencies,
  features,
  renamed and path dependencies,
  targets and resolve nodes,
  and `old_minimal` checks `target_directory` and `manifest_path` deserialization.
  These tests pass.
- Source read:
  answer 13 needs the library target name,
  dependencies including whether Tokio is among them,
  and the target folder;
  those are `Package::targets` (`Target::name` and `kind`),
  `Package::dependencies`/`Resolve::nodes`,
  and `Metadata::target_directory` in `src/lib.rs`.
- Status:
  pass.

### Maintenance audit

- Registry metadata and GitHub API:
  repository `oli-obk/cargo_metadata`,
  MIT,
  not archived or disabled,
  created 2017-01-24,
  pushed to 2026-04-10,
  216 stars and 104 forks at access time.
  Latest release 0.23.1 was published 2025-11-12;
  there has been no release in the 13 months since.
  Releases before it:
  0.23.0 (2025-09-29),
  0.22.0 (2025-08-18),
  0.21.0 (2025-07-10),
  0.20.0 (2025-05-27).
- GitHub API:
  main has commits after 0.23.1 through 2026-04-10,
  including PR 318 (`allow for more flexible options`),
  PR 319 (`Bump MSRV` to 1.88.0) and commit `4550e6d301` fixing the new Cargo error message test.
  These fixes are unreleased as of 2026-12-19.
- GitHub API:
  one issue was created or updated in the last 12 months:
  #321,
  open since 2026-09-03,
  no comments,
  saying `Metadata::root_package()` returns the current package instead of the workspace root package.
  The planned consumer does not call `root_package()`.
  There are 11 open issues in total;
  the rest predate 2025-12-19.
- GitHub API:
  the 10 most recently updated pull requests were inspected:
  #320 open since 2026-04-16 with one author comment,
  #318 merged 2026-04-10 after a 42-day review by `oli-obk` and 10 review comments,
  #319 merged 2026-04-06 the day after opening with an approval,
  #317 merged 2025-11-12 with maintainer review,
  #316 open since 2025-11-07 with a maintainer reply and author response,
  #315,
  #314 and #313 open since 2025-11-05 with no maintainer response,
  #309 merged 2025-11-02 after a 24-day review,
  and #123 is a 2020 merge.
  `oli-obk` is the merger of the recent PRs and responds to pings and reviews.
- GitHub API:
  contributors total 92;
  `oli-obk` has 277 contributions,
  followed by `rosymati` 22 and `ehuss` 21.
  This is a single-maintainer project with review and merge activity in 2026.
- Security:
  GitHub global advisories API returned no advisory for `cargo_metadata` in the Rust ecosystem;
  the RustSec package page returned HTTP 404.
  A missing page and empty advisory list are weak evidence of no advisory,
  not proof.
- Classification:
  maintained by one active maintainer,
  slow release cadence with unreleased fixes,
  no hard-gate failure;
  revisit on a release after 0.23.1 or if the tool starts needing `root_package()`.

### Human auditability

- Source read:
  production source for the consumed default features is about 1,926 lines across the five always-compiled files
  (`src/lib.rs` 1,330 including its small test module,
  `src/dependency.rs` 87,
  `src/diagnostic.rs` 160,
  `src/errors.rs` 52,
  `src/messages.rs` 297);
  `src/libtest.rs` (165) is behind the unused `unstable` feature.
- Runtime dependencies:
  six direct crates;
  17 packages in the default-feature lock including the crate.
  Event buses,
  plugin handshakes,
  generated code,
  credentials and network:
  none.
  The only subprocess is `cargo metadata`.
- Trade-off:
  the crate is a typed wrapper over Cargo's declared JSON format,
  so audit surface is small and mostly data types;
  its maintenance and Cargo-version test drift are the main ongoing costs.

## Execution manifest and limits

- Candidate and revision:
  `cargo_metadata` 0.23.1,
  upstream commit `c08e66cdf534313085ef810ce6f2e0df8a83fc50`,
  crate checksum `ef987d17b0a113becdd19d3d0022d04d7ef41f9efe4f3fb63ac44ba61df3ade9`.
- Top-level commands run:
  `cargo fetch --manifest-path tests/all/Cargo.toml`,
  `cargo test --offline --no-fail-fast`,
  `cargo test --offline --all-features --no-fail-fast`,
  `cargo clippy --offline --all-features -- -Dwarnings`,
  `cargo fmt -- --check`,
  and direct `cargo metadata` invocations for diagnosis.
- Inspected before execution:
  upstream `Cargo.toml`,
  `tests/all/Cargo.toml`,
  `tests/selftest.rs`,
  `tests/test_samples.rs`,
  workflows,
  and all production `src/` files.
  The test suite invokes `cargo metadata` and `cargo -V` as subprocesses;
  the fixture fetch downloaded only `bitflags` 1.0.4 from crates.io.
- Environment and bounds:
  scratch clone under `${HOME}/temp/agent/pi-vet-cargo_metadata-scratch/`,
  Linux x86_64,
  `systemd-run --user --scope --slice=agent-work.slice --expand-environment=no` with `CPUQuota=200%`,
  `MemoryMax=2G`,
  `TasksMax=1024`,
  `IOWeight=10`;
  no container was used,
  no credential file was exported or written,
  and after the fixture fetch cargo ran with `--offline`.
  The test commands were bounded by `timeout 600` or shorter.
- Deviation:
  this manifest was recorded from the run log after the commands ran,
  not written before the first execution.
  Commands were still confined to the scratch clone and capped scope after source inspection.

## Hard-gate outcome

- License:
  pass.
- Source inspectable and mapped to artifact:
  pass.
- No build script,
  native,
  Wasm or prebuilt artifact:
  pass.
- No `unsafe` in the consumed path:
  pass.
- Dependency surface and licensing:
  pass.
- Required Linux x86_64 build:
  pass.
- Security boundary for parsed Cargo metadata:
  pass on the consumed path;
  metadata parsing uses serde_json's default recursion limit,
  and the unbounded recursion switch is only in the unused `parse_stream` iterator.
- Reproducible validation:
  pass on the consumed surface,
  with two upstream test assertions failing against current Cargo output as diagnosed above.
- Catalog policy:
  pass on release age and license;
  0.23.1 is older than one day,
  and the repository's `trustPolicyIgnoreAfter = 525600` skips the trust check
  for releases older than 365 days.
  The crate's checksum and source match were checked directly here regardless.

No hard gate failed.

## Scored concerns and evidence limits

No weighted scoring was done:
this report vets one already-chosen dependency and does not compare validated finalists.

Concerns a future comparison should weigh:

- last release 2025-11-12,
  with upstream main fixes through 2026-04-10 unreleased;
- two upstream test assertions are stale against Cargo 1.102.0-nightly
  (`error1` and `build_dir`),
  and the published crate omits the fixture folders those tests need;
- a single primary maintainer;
- the open `root_package()` documentation issue #321,
  which the planned use does not touch;
- `Message::parse_stream` disables serde_json's recursion limit,
  so any future use of that stream parser should treat input depth as untrusted.

Evidence limits:

- no broad discovery,
  query schedule or saturation claim;
- no comparison against the local-types alternative or std-only alternative;
- no stable,
  beta or 1.86.0 test matrix;
- no Windows or macOS execution (out of scope for this run);
- no fuzzing,
  mutation or property suites exist upstream;
- release workflow was not run;
- no independent second-vendor review of this report was run.

## Catalog entry and decision about it

The owner's choice requires `cargo_metadata` in `rust-catalog.toml`,
and its catalog form would be `cargo_metadata = ">=0.23.1"` between `bytes` and `clap` in `[catalog]`.

This run added that line,
then ran the required `file-enforcer write`.
The tool parsed the repository,
found that no `package/**/Cargo.toml` uses `cargo_metadata`,
and removed the unused entry:
the output in `keep/file-enforcer-write-cargo-metadata.log` says `wrote rust-catalog.toml` with `written:1`,
and the after-write `git diff` was empty.
`rust-catalog.toml:12` sets `catalogPrune = true`;
`package/dependency-catalog/core-native/src/sync.rs:333-346` prunes every unused default or named entry on sync.

Decision:
this branch leaves `rust-catalog.toml` unchanged,
because an entry that no crate uses cannot pass the repository's own
`file-enforcer check` and `file-enforcer write` workflow,
and this brief forbids editing `package/fy/cli-rust`.
The entry must be added in the same change that declares
`cargo_metadata = { workspace = true }` in the consuming crate,
which is the `package/fy/cli-rust` work of the other run.
Once that crate exists,
`cargo_metadata = ">=0.23.1"` in `[catalog]` will be kept rather than pruned.
This disagrees with the brief's instruction to add the catalog entry now;
the evidence is the `file-enforcer write` log and the prune code above.

## Recommendation

`cargo_metadata` 0.23.1 passes the hard gates for the Rust cli-fy's metadata reader.
Use it at the catalog's `>=0.23.1` floor when `package/fy/cli-rust` declares the dependency,
and add the catalog entry together with that declaration so `catalogPrune` keeps it.
Revisit when a release after 0.23.1 appears (it would carry the unreleased main fixes),
or if the tool starts using `Metadata::root_package()` while issue #321 is open.

This is a vetting result,
not a product change:
no crate was added to `package/fy/cli-rust` and no decision record was edited.
The report is unapproved and non-final.
