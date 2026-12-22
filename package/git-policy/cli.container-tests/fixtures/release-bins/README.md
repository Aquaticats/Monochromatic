# Release executable-list guard reference fixtures

Run `pants --no-pantsd export-codegen //package/git-policy/cli.container-tests:test.release-bins`
to test the live declarations and replay these recorded controls.
The wrapper's `test.unit` task includes this check.

## Boundary

These fixtures freeze the pure comparisons of
`package/git-policy/cli/bin/native-release-bins.unit.test.ts`
at commit `4f99689a7756fec443314b6917628f6f9f565143`.

The guard reads four texts:

- manifest:
  `package/git-policy/cli/Cargo.toml`
- workflow:
  `.github/workflows/cargo-publish.yml`
- release check:
  `package/crate-release/cli/releasable-crates.json`
- toolchain lock:
  `chromapm.lock.json`

It compares the sorted `[[bin]]` names of the manifest against four lists:

- `the release job builds (cargo build --bin)`:
  `--bin <next word>` lines in the workflow job.
- `the release job packages (bin=)`:
  trimmed `bin='<name>'` lines in the workflow job.
- `releasable-crates.json checkBins lists`:
  `[crate].checkBins`.
- `chromapm.lock.json installs`:
  `tools["cargo:<crate>"].bins`.

The live test name says "toolchain lock";
its code reads `chromapm.lock.json`.
The old proposal's `toolchain.lock.json` is not read and is not frozen here.

The manifest reader takes the first `name = "..."` line of each `[[bin]]` table.
The workflow reader slices from `  gpc-build-binary:` to `  gpc-create-release:`.
A missing start or end marker throws
`cargo-publish.yml has no gpc-build-binary: job followed by gpc-create-release:`.

Each disagreement line is:
`<label> <sorted list JSON>, but Cargo.toml declares <sorted manifest JSON>`.

## Revision and capture

- Capture commit:
  `4f99689a7756fec443314b6917628f6f9f565143`.
- Source test:
  `package/git-policy/cli/bin/native-release-bins.unit.test.ts`.
- The capture ran the live TypeScript functions after Node's `stripTypeScriptTypes`
  stripped only type annotations.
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
  exact copies of the four real inputs at the capture commit.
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
- `absent-job`:
  the missing-job error message named in the boundary section.
- `empty-job`:
  two disagreements,
  one each for the empty built and packaged lists.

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

The directory `small-example/cases/supported-pass/inputs/` holds the workflow text;
its `jobs` has the two markers with one `--bin` line and one `bin='...'` line between them.
The small example `releasable-crates.json` holds one crate entry with `checkBins`,
and its `chromapm.lock.json` holds one tool entry with `bins`.

Real manifest evidence:

- `real-inputs/Cargo.toml.fixture` declares `["monochromatic-git-policy-cli"]`.
- The live test also asserts the real manifest declares at least one executable;
  `cases.json` records `declaredBinsPositive: true`.
- `disagreements` itself returns `[]` when the manifest has no `[[bin]]` and all
  four lists are empty;
  the non-empty check is a separate assertion in the live test.

## Reproduce

For the original TypeScript control, use the capture revision in a prepared checkout.

```sh
# repository root
node package/git-policy/cli/bin/native-release-bins.unit.test.ts
```

## Limitations

- The fixtures freeze the comparison functions and the absent-job error.
  They do not freeze `realSources()` file reads,
  the separate non-empty manifest test
  beyond `declaredBinsPositive`,
  or the Rust path-pin test in
  `package/git-policy/cli/src/checking_the_source_tree_against_the_rules/release_bins_tests.rs`.
- `JSON.parse` errors,
  a missing crate entry and a missing tool entry are not separate cases.
  A missing `checkBins` or `bins` is treated as an empty list by the live TypeScript.
- `real-inputs/` is a snapshot at the capture commit;
  later repository edits do not change it.

## Keeping fixture files out of release discovery

On 2026-12-21T21:28:28-05:00 Codex changed the captured manifests to `Cargo.toml.fixture`.
The release registry test found the old name among real version pins.
Each manifest keeps its original bytes.
The real checkout paths in `sourceInputs` stay unchanged.
