# Rustdoc types for the Rust cli-fy --list: technology vet (2026-12-19)

Not final and not approved (rule `SGO`).
This report vets the hard gates and source of `rustdoc-types` 0.61.0,
the crate the owner chose on 2026-12-19 for the Rust cli-fy `--list` command.
A Pi writer on the writer pool wrote this report and checked only the items named in its sections;
no independent reviewer has read it,
and the owner has not approved it.

What is settled:
`rustdoc-types` 0.61.0 passes every applied hard gate,
its published source maps to tag `v0.61.0`,
and the pinned nightly rustdoc writes JSON format version 61,
which is the crate's `FORMAT_VERSION`.

What is open:
`rust-catalog.toml` carries `rustdoc-types = ">=0.61.0"` with the reason beside it,
but no first-party crate depends on it on this branch yet.
`catalogPrune = true` therefore removes the entry on `file-enforcer write`,
and `file-enforcer check` reports the drift until `package/fy/cli-rust`,
built by another run,
declares the dependency or the branches merge.
No weighted score is given because this is a hard-gate and source audit of one owner-chosen dependency,
not a comparison of validated finalists.

## Report metadata

- Subject:
  `rustdoc-types` 0.61.0.
- Decision scope:
  which crate parses rustdoc JSON for the Rust cli-fy `--list` command,
  for question 13 of
  [`doc/decision/fs-id-gets-a-command-of-its-own-and-rust-gets-a-cli-fy.md`](../decision/fs-id-gets-a-command-of-its-own-and-rust-gets-a-cli-fy.md).
- Started:
  2026-12-19T00:09:53-05:00.
  Last updated:
  2026-12-19T00:23:56-05:00.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`
  (2026-12-15T09:50:59-05:00),
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
  `.claude/skills/choosing-technology/SKILL.md` was byte-identical (`cmp` printed nothing).
- Compatibility fingerprint:
  `28636fbe0e861f2508fccb1a2aacdc2ea4aae36ff3119a84ed4dec0998e26202`.
  Input:
  section "Fingerprint input".
  Computed with Node's SHA-256 over the RFC 8785 canonical JSON of that input,
  whose set-valued arrays and deployment keys were sorted by UTF-16 code units.
- Active audit owner:
  the Pi writer of the run `pi-vet-rustdoc-types`,
  2026-12-19.
- Prior compatible report:
  none found under `doc/audit/`;
  this is the first report for this subject.

## Context and hard constraints

On 2026-12-19 the owner answered question 13 of the Rust cli-fy design,
"Libraries",
by choosing "Add cargo_metadata + rustdoc-types",
and the decision record notes that `rustdoc-types` has to match the format version of the nightly rustdoc it reads.
This run vets only `rustdoc-types`;
`cargo_metadata` and `package/fy/cli-rust` belong to other runs.

The command's `--list` reads rustdoc's JSON output for repository crates,
written by the repository's always-latest nightly toolchain.
That JSON carries a top-level `format_version`,
and `rustdoc-types` releases follow it:
the crate's own documentation in `src/lib.rs` says consuming code should assert that `FORMAT_VERSION` matches the format version it supports,
and the changelog records that the crate version corresponds to `FORMAT_VERSION`.

Hard constraints applied:

- H1:
  the crate version tracks the rustdoc JSON `FORMAT_VERSION` emitted by the repository's always-latest nightly rustdoc.
- H2:
  license compatible with `LGPL-3.0-or-later`,
  the repository's crate license.
- H3:
  source inspectable and mapped to the published artifact.
- H4:
  no `unsafe` code,
  build script,
  native,
  Wasm or prebuilt artifact in the used path.
- H5:
  crates.io release obeys the repository's `minimumReleaseAge` and `trustPolicy`.

Base category:
inspectable open-source local technology.

Overlays:

- high-trust execution in an agent,
  plugin,
  hook,
  CI runner,
  or credential boundary:
  the crate runs inside the Rust cli-fy command and parses rustdoc JSON.
- native,
  Wasm,
  prebuilt binary,
  or generated-code boundary:
  `serde_derive` generates the serialization and deserialization implementations at compile time;
  no native,
  Wasm or prebuilt artifact is present.
- Incumbent replacement:
  not applicable;
  no first-party crate parses rustdoc JSON today.
- Sensitive data,
  privacy,
  compliance,
  residency,
  retention or geography:
  not applicable;
  the crate handles no credentials,
  network or personal data.
- Multi-platform or browser-baseline claim:
  not applicable;
  the stated deployment is Linux x86_64.

## Version matching between the catalog, the daily update and `--list`

Measured on 2026-12-19:

- The repository toolchain is `nightly-2026-12-18` (`chromapm.lock.json`,
  `rust` row).
  `rustdoc --version` printed `rustdoc 1.102.0-nightly (781473635 2026-12-17)`.
- Running that `rustdoc --edition 2024 --crate-type lib -Z unstable-options --output-format json`
  on a one-function scratch fixture wrote JSON with top-level `"format_version": 61`.
- `rustdoc-types` 0.61.0 declares `pub const FORMAT_VERSION: u32 = 61` at `src/lib.rs:117`,
  and its changelog for 0.61.0 records `Format Version: 61`.

The catalog entry added by this change is the default-catalog floor `rustdoc-types = ">=0.61.0"`,
the form the catalog's other registry entries take.
The daily update keeps the two sides moving together as follows:

- The repository toolchain group runs `chromapm:update` and `chromapm:install`,
  resolving `rust@nightly` to the newest dated nightly and installing it.
- The dependency-locks group in the same daily run runs `cargo-shadow update`,
  `catalog:tighten`,
  `sync:files`,
  `pnpm install`,
  `cargo-shadow install` and the frozen checks.
  `cargo-shadow update` re-resolves each `Cargo.lock` to the newest release older than `minimumReleaseAge`
  (1440 minutes) that passes `trustPolicy`;
  `catalog:tighten` raises each default-catalog `>=` floor to the highest locked version.
- Because the crate version equals `FORMAT_VERSION` and the floor is open-ended,
  a new `rustdoc-types` release raises the lock and then the floor on a daily run,
  without a catalogue change of form.
  Both groups run in the same daily update,
  so in the steady state the lock and the nightly follow each other night by night.

They are not atomically locked together,
so a mismatch is a normal transient state:
a nightly can bump rustdoc's format version before the matching `rustdoc-types` release exists or before it passes the one-day release age,
the dependency group can fail or be held while the toolchain group lands,
or a crate release can arrive before a nightly that contains the matching rustdoc source.
The library itself does not enforce the match:
`Crate::format_version` is an ordinary deserialized field,
and `FORMAT_VERSION` is a constant.
`--list` must therefore:

- read the JSON's top-level `format_version` before deserializing the whole document into `rustdoc_types::Crate`,
  because a breaking schema change can make full deserialization fail first;
- compare it with `rustdoc_types::FORMAT_VERSION`;
- on a difference,
  exit nonzero and write a diagnostic naming both versions and the two ways to fix it:
  move the crate floor and lock to the matching `rustdoc-types` release,
  or move the toolchain to a nightly whose rustdoc emits the crate's format version;
- print no list,
  no partial output and no panic;
- if the versions match but deserialization still fails,
  report the serde error rather than treating the JSON as a different format version.

A scratch consumer check confirmed both branches:
nightly JSON with `format_version` 61 deserialized and listed `add`,
while the same JSON edited to `"format_version": 999` failed with
`rustdoc JSON format version 999 does not match rustdoc-types FORMAT_VERSION 61` and exit status 1.

## Discovery and alternatives

Discovery saturation was not performed for this report,
for the same reason as the repository's single-dependency vet of `miniz_oxide` and `adler2`:
the owner's answer 13 already names the candidate,
and this run's task is the hard-gate and source audit of `rustdoc-types`,
not a new selection.
The planning document's question 13 names the alternatives the owner ranked below it:
only catalog crates already in `rust-catalog.toml`,
with local metadata and rustdoc structures,
and a standard-library implementation with as few crates as possible.
This report makes no independent ranking among those options and recommends nothing about them.
Its limit:
it answers whether `rustdoc-types` passes the gates,
not whether it is the best possible candidate.

## Evidence records

All facts were read on 2026-12-19 from crates.io,
the `rust-lang/rustdoc-types` GitHub repository through `gh`,
the published 0.61.0 crate archive,
and local runs on Linux x86_64 with the repository's `nightly-2026-12-18` toolchain.

### License and terms

- crates.io reports `MIT OR Apache-2.0` for 0.61.0.
- The published crate carries `LICENSE-MIT` and `LICENSE-APACHE`;
  `Cargo.toml` declares `license = "MIT OR Apache-2.0"`.
- Status:
  pass.
  Both licenses are permissive and compatible with `LGPL-3.0-or-later`;
  no copyleft or attribution conflict was found.

### Provenance and source mapping

- Version and date:
  `rustdoc-types` 0.61.0,
  published 2026-07-29T10:14:57.617296Z.
- Crate archive checksum:
  `aa251f75d3b9d5d5d8317ce526dfa4a040c15938d82fd3a5443d103f30a66932`,
  matching the crates.io checksum and the local archive SHA-256.
- `.cargo_vcs_info.json` records commit `2e63bdc44b94e86fe12d6e0034d1ed9c2ac6e9dc`.
- The GitHub tag `v0.61.0` resolves to `2e63bdc44b94e86fe12d6e0034d1ed9c2ac6e9dc`.
  `diff -ru` between the extracted registry `src/` and the `v0.61.0` archive `src/` printed nothing,
  as did the same comparison for `README.md` and `Cargo.toml.orig`.
- crates.io records Trusted Publishing data for 0.61.0:
  provider `github`,
  repository `rust-lang/rustdoc-types`,
  run id `30442899391`,
  sha `2e63bdc44b94e86fe12d6e0034d1ed9c2ac6e9dc`.
- Since the tag,
  `main` changed only `.github/workflows/CI.yml` and `.github/workflows/release.yml`
  (diff `v0.61.0..main` shows those two files);
  `src/lib.rs`,
  `src/tests.rs`,
  `README.md` and `Cargo.toml` are unchanged.
- Status:
  pass.

### Native, Wasm, build scripts, unsafe and generated code

- Published `Cargo.toml` has `build = false`;
  the repository has no `build.rs`,
  proc-macro crate,
  `links` key or native/Wasm artifact.
- `rg` over `src/` finds no `unsafe` code,
  no `extern "C"` declarations,
  no process,
  network or filesystem calls.
  The word `unsafe` appears only in documentation and field names such as `is_unsafe`.
- The production source imports `std::collections::HashMap`,
  `std::path::PathBuf`,
  `serde_derive::{Deserialize, Serialize}` and,
  behind the optional `rustc-hash` feature,
  `rustc_hash::FxHashMap`.
- Generated-code boundary:
  `serde_derive` is a procedural macro dependency declared in `Cargo.toml`;
  `rkyv_0_8`,
  when enabled,
  adds `rkyv` derives.
  The default build uses only `serde_derive`;
  it is the standard serde derive crate and is already a transitive dependency in repository Cargo locks.
- Status:
  pass.
  No native,
  Wasm,
  prebuilt or non-inspectable artifact is used.

### Dependency surface

- Normal,
  non-optional dependencies in `Cargo.toml`:
  `serde` (`1.0.186`) and `serde_derive` (`1.0.186`).
- Optional normal dependencies:
  `rustc-hash` (`2`),
  `rkyv` (`0.8`).
  The repository's planned use does not enable either optional feature.
- Build dependencies:
  none.
- Development dependencies:
  `postcard` (`1`,
  default features off,
  `alloc`) and `serde_json` (`1`),
  used only by upstream tests.
- The published `Cargo.lock` resolves the default-feature runtime tree to:
  `serde 1.0.228`,
  `serde_core 1.0.228`,
  `serde_derive 1.0.228`,
  `proc-macro2 1.0.106`,
  `quote 1.0.45`,
  `syn 2.0.118` and `unicode-ident 1.0.24`.
  Optional feature trees,
  including `rkyv` and its many crates,
  appear in that lock but are not enabled by default.
- No lifecycle scripts or downloaded artifacts exist in the package.
- Same-author packages:
  the runtime tree does not share `rustdoc-types`' authors;
  the serde family shares the serde maintainer.
- Status:
  pass.

### Production source read

Read whole:
`src/lib.rs` (1863 lines,
including doc comments) and `src/tests.rs` (169 lines).

- The file is almost entirely data declarations for rustdoc's JSON schema:
  `Crate`,
  `Target`,
  `Item`,
  `ItemEnum`,
  `ItemKind`,
  `Type`,
  `Function`,
  `Trait`,
  `Impl`,
  `Span`,
  `Path`,
  attributes,
  generics and the other JSON types.
- `Crate` at `src/lib.rs:122` carries `format_version: u32` at `src/lib.rs:145`.
- `FORMAT_VERSION` and its documentation sit at `src/lib.rs:104` to `src/lib.rs:117`;
  the documentation says the integer is incremented with every breaking change and that consuming code should assert the match.
- The only non-derive logic is `ItemEnum::item_kind` at `src/lib.rs:932` to `src/lib.rs:968`,
  an exhaustive match from each `ItemEnum` variant to `ItemKind`,
  including `ProcMacro` by `MacroKind`.
- There is no `unwrap`,
  `expect`,
  panic,
  `todo!`,
  `unimplemented!` or `unreachable!` in production source;
  those tokens occur only in doc examples and tests.
- Serde attributes are limited to `rename` and `rename_all = "snake_case"` mappings for JSON field names.
- `ItemEnum::item_kind` is exhaustive,
  so a new enum variant is a compile error rather than a silent fallback.
- Status:
  pass.
  The production surface is schema definitions plus one total match.

### Tests and continuous integration

Upstream inventory:

- `.github/workflows/CI.yml` has one job,
  `cargo-test`,
  on `ubuntu-latest`:
  pinned `actions/checkout`,
  Rust 1.85.0,
  pinned `cargo-hack`,
  pinned `Swatinem/rust-cache`,
  then `cargo hack test --feature-powerset --locked`.
- `.github/workflows/release.yml` runs on tags `v*`:
  pinned `actions/checkout`,
  `rust-lang/crates-io-auth-action` for Trusted Publishing,
  then `cargo publish`.
- `src/tests.rs` has three default tests:
  `test_struct_info_roundtrip`,
  `test_union_info_roundtrip` and `test_stability`.
  They round-trip small synthetic values through `serde_json` and `postcard`.
  With `rkyv_0_8`,
  a fourth test `rkyv::test_rkyv_roundtrip` runs.
- Doctests:
  27 passed,
  7 ignored,
  plus 2 ignored doctests in a second target.
- No integration test feeds real rustdoc JSON to the crate.
- Search found no fuzzing targets,
  mutation-testing configuration or property tests.

Runs performed here:

- Built and tested the published 0.61.0 source and its locked dependencies,
  with the repository's `nightly-2026-12-18` toolchain,
  in a network-disabled user namespace and a capped systemd user scope.
- Feature combinations matching the upstream feature powerset:
  `--no-default-features`,
  `--no-default-features --features rustc-hash`,
  `--no-default-features --features rkyv_0_8`,
  and `--no-default-features --features rustc-hash,rkyv_0_8`.
- In all four combinations the unit tests passed (3 without `rkyv_0_8`,
  4 with it),
  with 0 failed;
  all doctests passed (27 passed,
  7 and 2 ignored).
- Not run:
  the exact Rust 1.85.0 MSRV,
  because that toolchain is not installed here (stable and recent nightlies are);
  macOS,
  Windows and Wasm,
  because the repository deploys this on Linux x86_64 and the upstream CI runs Ubuntu only.
  Neither can affect the used path,
  which is pure Rust with the default features on Linux x86_64.

### Execution manifest

- Candidate:
  `rustdoc-types` 0.61.0,
  archive SHA-256 `aa251f75d3b9d5d5d8317ce526dfa4a040c15938d82fd3a5443d103f30a66932`,
  source cloned from `https://github.com/rust-lang/rustdoc-types` at tag `v0.61.0`
  (`2e63bdc44b94e86fe12d6e0034d1ed9c2ac6e9dc`).
- Top-level commands:
  `cargo fetch --locked --manifest-path .../Cargo.toml` into a private `CARGO_HOME` in the run scratch;
  then offline `cargo test --locked --offline --manifest-path .../Cargo.toml` with each feature combination listed under "Tests and continuous integration";
  and an offline `cargo run` of a scratch consumer binary that reads the fixture JSON produced by the pinned nightly `rustdoc`.
- Stated reads,
  writes and subprocesses:
  Cargo reads the extracted crate and its private registry cache,
  writes only under the run scratch (`CARGO_TARGET_DIR`,
  `CARGO_BUILD_BUILD_DIR`,
  `CARGO_HOME`,
  disposable `HOME` and `TMPDIR`);
  it starts `rustc` for compilation and the test binaries/doctests;
  `rustdoc` ran directly on one scratch fixture source file.
  No test or production code opens a network endpoint,
  reads credentials,
  or spawns a process.
- Limits:
  each run used `systemd-run --user --scope --slice=agent-work.slice`,
  `CPUQuota=200%`,
  `MemoryMax=2G`,
  `TasksMax=1024`,
  `IOWeight=30`,
  and `unshare --user --map-root-user --net` with `CARGO_NET_OFFLINE=true` after the fetch phase.
  Each test command had a bounded wall-clock ceiling.
- Environment policy:
  no ambient credentials were passed;
  `env -i` set only a disposable `HOME`,
  scratch `TMPDIR`,
  `PATH`,
  `CARGO_HOME`,
  `CARGO_TARGET_DIR`,
  `CARGO_BUILD_BUILD_DIR` and offline settings.
  The first test run read the host `.cargo/config.toml` build-dir setting and put its intermediates under the host build cache;
  every later run set `CARGO_BUILD_BUILD_DIR` inside the scratch,
  and no repository file or test input was written outside the scratch.
- Success condition:
  each command exited 0 and its output named the expected tests and passed counts.
  Failure condition:
  a nonzero status,
  missing test name,
  or a consumer parse error would have stopped the vet.

### Consumer boundary

A scratch crate with a path dependency on the extracted `rustdoc-types` 0.61.0 and `serde_json` 1.0.150
read the JSON emitted by `rustdoc 1.102.0-nightly (781473635 2026-12-17)` for a one-function fixture.
It read the top-level `format_version` first,
compared it with `rustdoc_types::FORMAT_VERSION`,
then deserialized into `rustdoc_types::Crate` and listed function items.

- Valid JSON (`format_version` 61):
  printed `ok format_version=61 crate_format_version=61 index=2 functions=["add"]`,
  exit 0.
- JSON edited to `format_version` 999:
  failed before full deserialization with
  `rustdoc JSON format version 999 does not match rustdoc-types FORMAT_VERSION 61`,
  exit 1.

This exercises the library at the boundary the repository will consume:
actual nightly rustdoc JSON,
the version check,
and the item index.

### Maintenance

- Releases on crates.io:
  0.57.1 (2026-03-04),
  0.57.2 and 0.57.3 (2026-03-12),
  0.57.4 (2026-06-19),
  0.58.0 (2026-06-24),
  0.59.0 (2026-06-26),
  0.60.0 (2026-06-30),
  0.61.0 (2026-07-29).
  Latest release is 0.61.0,
  about 4.7 months before this audit;
  no release since.
- No release was needed since 0.61.0 for this repository:
  upstream rustdoc still emits format version 61 on `nightly-2026-12-18`,
  and the crate source on `main` is unchanged since the release.
- Repository commits since 2025-12-19:
  release bumps and schema updates through July 2026,
  then CI and default-branch maintenance in October and November 2026
  (PR 74 renamed the default branch to `main` on 2026-10-27;
  PR 73 merged 2026-11-10 after review approved by `ubiratansoares`,
  pinning actions and reducing workflow permissions).
- Contributors:
  `aDotInTheVoid` leads with 110 commits and is the recent maintainer answering issues and preparing releases;
  `GuillaumeGomez` has 12 and handles several release bumps;
  the crates.io owner is `rust-lang-owner`,
  and releases use GitHub Trusted Publishing.
- Issues and pull requests updated since 2025-12-19:
  21 items (4 issues and 17 pull requests;
  more than 20 items,
  so all 4 issues and the 10 most recently updated pull requests' metadata were read;
  PR 73's body,
  comments,
  review and files and PR 71's files were read).
  Issues:
  #68 (docs.rs asked for a 0.58 release,
  closed by `GuillaumeGomez` on 2026-06-24;
  `aDotInTheVoid` explained that the manual changelog is the blocker to automation);
  #60 (rename default branch,
  open,
  resolved by PR 74);
  #57 (`ExternalCrate` version and package name request,
  open,
  answered with the tracking approach);
  #18 (automate update and publish,
  open since 2022,
  updated 2026-06-28;
  trusted publishing landed,
  automatic updates remain open).
  Pull requests:
  PR 74,
  73,
  72,
  71,
  70,
  69,
  66,
  65 and 64 are merged,
  with recent CI maintenance reviewed and merged;
  PR 67 (Renovate configuration) is open with no comments or reviews.
- Maintainer actions:
  releases are manual and the changelog is written by hand;
  0.58.0 through 0.61.0 arrived within days to weeks of rustdoc schema changes in June and July 2026.
- Security disclosures:
  GitHub security advisories returned an empty list;
  the RustSec package page returned HTTP 404 (no advisory found;
  a missing page is weaker evidence than an advisory list).
- Classification:
  active maintenance through November 2026,
  manual release process,
  one recent primary maintainer plus Rust project ownership,
  low-signal issue tracker,
  no release for about 4.7 months because the format version did not move.

### Human-auditability

- Non-test source:
  one file,
  `src/lib.rs`,
  1863 lines,
  largely type definitions and their doc comments;
  one 37-line function carries logic.
- Runtime dependency tree with default features:
  seven crates including `rustdoc-types` itself (serde,
  serde_core,
  serde_derive,
  proc-macro2,
  quote,
  syn,
  unicode-ident).
  The optional `rkyv_0_8` feature would add a much larger tree and is not enabled by the planned use.
- Control flow:
  no event bus,
  plugin handshake,
  credentials,
  network,
  child process,
  filesystem writes or generated code in this crate beyond serde derives.
- Trade-off:
  the crate mirrors rustc's unstable schema and has almost no logic of its own;
  it gives typed access to every rustdoc item at the cost of tracking rustdoc's format version through releases.
  Its small production surface is easy to audit;
  the generated serde implementations and the serde proc-macro dependency are not re-audited here,
  and serde is already an incumbent catalog dependency in this repository.

## Hard-gate outcome

- Category fit:
  pass,
  types for rustdoc JSON output.
- License and terms:
  pass,
  `MIT OR Apache-2.0`.
- Provenance and inspectability:
  pass,
  published source matches tag `v0.61.0`,
  Trusted Publishing data names the same commit.
- Native,
  Wasm,
  prebuilt or uninspectable artifact:
  pass,
  none;
  only inspected serde derive generation.
- Unsafe code or build script in the used path:
  pass,
  none.
- Security boundary:
  pass.
  Safe Rust plus serde deserialization;
  no network,
  process,
  credentials or filesystem writes.
  `--list` should still bound memory for large rustdoc JSON files and must check `format_version` first as described under "Version matching between the catalog,
  the daily update and `--list`".
- Required platform:
  pass for Linux x86_64;
  the crate is pure Rust and the upstream CI is Ubuntu.
- Reproducible validation:
  pass on `nightly-2026-12-18` with all feature combinations and the real rustdoc JSON consumer check.

No hard gate failed.

## Scored concerns and evidence limits

No weighted score is given:
scoring applies to a comparison of at least two validated finalists,
and this report vets one dependency chosen by the owner.

Concerns a later comparison or review should weigh:

- Upstream tests are thin:
  three unit round-trips on small synthetic values and doctests,
  with no real rustdoc JSON fixture in upstream CI.
  The consumer check here covers one small fixture only,
  not a large repository crate.
- The `rkyv_0_8` optional feature adds a large dependency tree;
  the planned use should keep default features,
  or enable only `rustc-hash` if measured useful.
- Releases are manual and the changelog is hand-written;
  a future rustdoc format bump can wait for a maintainer release,
  which is why the runtime `format_version` check is required.
- One recent primary maintainer plus Rust project ownership;
  a maintainer change is a revisit trigger.
- No fuzzing,
  mutation testing or property testing was found.
- The exact MSRV 1.85.0,
  macOS,
  Windows and Wasm jobs were not run here;
  the crate has no platform-specific code and the repository consumes it on Linux x86_64 nightly.

Evidence limits:

- Source audit read the published 0.61.0 crate and the upstream repository at tag `v0.61.0` and `main`;
  the `serde_derive` and optional `rkyv` dependency sources were not audited in depth.
- Maintenance evidence used the GitHub API issue and pull-request metadata and bodies;
  not every comment on every older item was read.
- The consumer check parsed one small fixture and one version-mismatch copy;
  it is not a corpus of large repository crates.

## Recommendation

Add and use `rustdoc-types` 0.61.0 through the catalog as `>=0.61.0` with default features.
It passes every applied hard gate.
Keep the `--list` implementation's `format_version` check against `rustdoc_types::FORMAT_VERSION`
and its refusal on mismatch,
as described under "Version matching between the catalog,
the daily update and `--list`".
Revisit when the nightly rustdoc format version moves ahead of the newest trusted `rustdoc-types` release,
when the upstream release or maintainer cadence changes,
or if the tool enables an optional feature with a larger dependency tree.

## Catalog entry and branch state

The entry added to `rust-catalog.toml` is:

```toml
# rust-catalog.toml
rustdoc-types = ">=0.61.0"
```

with a comment beside it stating the version-to-`FORMAT_VERSION` correspondence,
the daily update's tracking and the `--list` mismatch rule.
`file-enforcer write` was run after adding it.
Because `catalogPrune = true` and no crate in this branch depends on `rustdoc-types` yet,
that run pruned the entry (the only file written was `rust-catalog.toml` back to the pre-edit state).
The entry was restored for the commit so it merges with the `package/fy/cli-rust` run that declares the dependency;
until then `file-enforcer check` reports `rust-catalog.toml` drift for this entry.
The consumer branch or merge must make a crate depend on it,
or prune it and let that crate's literal be adopted by the sync.

## Fingerprint input

Every field the skill names,
with its value.
The set-valued arrays (hard constraints,
base categories,
overlays) and deployment keys are sorted by raw UTF-16 code-unit order,
serialized as RFC 8785 canonical JSON,
and hashed as UTF-8 with SHA-256.

```json
{
  "schemaVersion": 1,
  "subject": "rustdoc-types 0.61.0",
  "decisionScope": "Which crate parses rustdoc JSON for the Rust cli-fy --list command, for question 13 of doc/decision/fs-id-gets-a-command-of-its-own-and-rust-gets-a-cli-fy.md",
  "hardConstraints": [
    "crates.io release obeys the repository minimumReleaseAge and trustPolicy",
    "license compatible with LGPL-3.0-or-later, the repository crate license",
    "no unsafe code, build script, native, Wasm or prebuilt artifact in the used path",
    "source is inspectable and maps to the published artifact",
    "the crate version tracks rustdoc JSON FORMAT_VERSION emitted by the repository always-latest nightly rustdoc"
  ],
  "deployment": {
    "consumer": "package/fy/cli-rust",
    "ecosystem": "Rust",
    "input": "rustdoc JSON emitted by the repository nightly rustdoc for repository crates",
    "platform": "Linux x86_64",
    "toolchain": "nightly-2026-12-18"
  },
  "trustBoundary": "runs inside the Rust cli-fy command and parses rustdoc JSON generated by the local nightly rustdoc from repository crate sources; no credentials, network input or child processes",
  "incumbent": null,
  "baseCategories": [
    "inspectable open-source local technology"
  ],
  "overlays": [
    "high-trust execution in an agent, plugin, hook, CI runner, or credential boundary",
    "native, Wasm, prebuilt binary, or generated-code boundary"
  ]
}
```
