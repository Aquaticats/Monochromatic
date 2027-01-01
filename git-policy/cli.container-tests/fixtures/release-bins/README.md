# Release executable-list guard reference fixtures

Run `pants --no-pantsd export-codegen //package/git-policy/cli.container-tests:test.release-bins`
to test the live declarations and replay these recorded controls.
The wrapper's `test.unit` task includes this check.

## Boundary

These fixtures freeze the pure comparisons of `package/git-policy/cli/bin/native-release-bins.unit.test.ts`
at commit `4f99689a7756fec443314b6917628f6f9f565143`.

The guard reads three texts:

- manifest:
  `package/git-policy/cli/Cargo.toml`
- release registry:
  `package/crate-release/cli/releasable-crates.json`
- toolchain lock:
  `chromapm.lock.json`

It compares the sorted `[[bin]]` names of the manifest against two lists:

- `releasable-crates.json checkBins lists`:
  `[crate].checkBins`.
- `chromapm.lock.json installs`:
  `tools["cargo:<crate>"].bins`.

The live test name says "toolchain lock";
its code reads `chromapm.lock.json`.
The old proposal's `toolchain.lock.json` is not read and is not frozen here.

The manifest reader takes the first `name = "..."` line of each `[[bin]]` table.

The publish workflow builds and packs exactly the binaries `checkBins` names,
for the targets of `[crate].githubRelease.builds`,
so an entry that lists no target releases nothing however well the names agree.
Such an entry throws
`releasable-crates.json entry <crate> has no githubRelease.builds, so no release builds or packs the binaries its checkBins lists`.
That the build job builds and packs exactly `checkBins` is held by
`package/monorepo-task/core-exec/src/crate-release-archive-step.unit.test.ts`,
not by these fixtures.

Each disagreement line is:
`<label> <sorted list JSON>, but Cargo.toml declares <sorted manifest JSON>`.

## Revision and capture

The captured TypeScript comparison also read the publish workflow and compared two lists of its Git wrapper job.
On 2026-12-24 the publish workflow gained one build job for every crate,
which takes its binaries from `checkBins`,
so the two lists,
the captured workflow copies and the cases about a missing or empty job were removed,
and the case `release-without-builds` was written for the rule that replaced them.
It is not from the TypeScript capture.

- Capture commit:
  `4f99689a7756fec443314b6917628f6f9f565143`.
- Source test:
  `package/git-policy/cli/bin/native-release-bins.unit.test.ts`.
- The capture ran the live TypeScript functions after Node's `stripTypeScriptTypes` stripped only type annotations.
- Each case ran twice on disposable copies;
  the two outputs were byte-identical.
- Nothing was normalized.
  The fixtures hold no timings,
  temporary paths or machine-dependent metadata.

## Fixtures

- `cases.json`:
  schema,
  repository-relative input paths,
  declared bins and expected outcomes.
- `small-example/cases/<case>/inputs/`:
  complete small inputs for each case.
- `real-inputs/`:
  copies of the manifest,
  the release registry and the tool lock at the capture commit.
  The `githubRelease.builds` of the Git wrapper's entry was added to the registry copy on 2026-12-24,
  because the capture predates the field.
  `cases.json` records the mutation applied to a disposable copy for each real-input case.

Small example cases and outcomes:

- `supported-pass`:
  no disagreements.
- `second-binary`:
  four disagreements naming `cli-git-planted-second`.
- `stale-chromapm-lock-bin-list`:
  one disagreement naming `chromapm.lock.json` and `cli-git-native`.
- `stale-releasable-check-bins`:
  one disagreement naming `releasable-crates.json` and `cli-git-native`.
- `release-without-builds`:
  the missing-builds error message named in the boundary section.

Small example `supported-pass` inputs:

```toml
# package/git-policy/cli.container-tests/fixtures/release-bins/small-example/cases/supported-pass/inputs/Cargo.toml.fixture
[package]
name = "monochromatic-git-policy-cli"
version = "0.0.0"

[[bin]]
name = "monochromatic-git-policy-cli"
path = "src/main.rs"
```

The small example `releasable-crates.json` holds one crate entry with `checkBins` and `githubRelease.builds`,
and its `chromapm.lock.json` holds one tool entry with `bins`.

Real manifest evidence:

- `real-inputs/Cargo.toml.fixture` declares `["monochromatic-git-policy-cli"]`.
- The live test also asserts the real manifest declares at least one executable;
  `cases.json` records `declaredBinsPositive: true`.
- `disagreements` itself refuses a manifest with no `[[bin]]`,
  so two empty lists never pass as agreement.

## Reproduce

For the original TypeScript control,
use the capture revision in a prepared checkout.

```sh
# repository root
node package/git-policy/cli/bin/native-release-bins.unit.test.ts
```

## Limitations

- The fixtures freeze the comparison functions and the missing-builds error.
  They do not freeze `realSources()` file reads,
  the separate non-empty manifest test beyond `declaredBinsPositive`,
  or the Rust path-pin test in
  `package/git-policy/cli/src/checking_the_source_tree_against_the_rules/release_bins_tests.rs`.
- `JSON.parse` errors,
  a missing crate entry (which the missing-builds rule refuses) and a missing tool entry are not separate cases.
  A missing `checkBins` or `bins` is treated as an empty list,
  as the captured TypeScript did.
- `real-inputs/` is a snapshot at the capture commit,
  with the one field named under "Fixtures" added;
  later repository edits do not change it.

## Keeping fixture files out of release discovery

On 2026-12-21T21:28:28-05:00 Codex changed the captured manifests to `Cargo.toml.fixture`.
The release registry test found the old name among real version pins.
Each manifest keeps its original bytes.
The real checkout paths in `sourceInputs` stay unchanged.
