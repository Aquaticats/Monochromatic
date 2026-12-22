# Snapshot source reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript snapshot modules.
Open:
the Rust port,
its test binding and the owner's review.

## Boundary and revision

These fixtures capture the container snapshot and layered build behavior of issue 6360.
The captured source revision is `392d0f685a746ea3fcd5407dd1d0f78d623cc1c1`.
`source.json` records each captured TypeScript source with its byte count and SHA-256 digest.
`index.json` records each suite file with its digest and size,
the capture revision and the case names of each suite.

The boundary covers these sources:

- `package/git-policy/cli/bin/native-wrapper-snapshot.ts`:
  crate lists,
  snapshot entries,
  entry copying,
  wrapper snapshot copying,
  verbatim relative links,
  rejected copies.
- `package/git-policy/cli/bin/native-test-snapshot.ts`:
  the source snapshot with `clippy.toml`,
  the repository settings file and the placement planning data.
- `package/git-policy/cli/bin/native-e2e-snapshot.ts`:
  the end-to-end snapshot over the wrapper tree.
- `package/git-policy/cli/bin/native-scanner-snapshot.ts`:
  vendoring the locked registry dependencies through a recorded Cargo response,
  the mapping rewrite and its refusals.
- `package/git-policy/cli/bin/native-nextest-snapshot.ts`:
  the pinned version,
  copy lines,
  cache lookup and the download status,
  checksum and rejected fetch paths.
- `package/git-policy/cli/bin/native-layered-build.ts`:
  image root constants,
  prelude and touched Cargo lines,
  dependency stand-ins from recorded `cargo metadata` output and their refusals.
- The immediate dependencies read by those modules:
  `native-test-settings-file.ts`,
  `native-verification-process.ts`,
  `command-deadline.ts` and `process-group-stop.ts`.
- The two TypeScript test files of the group are listed in `source.json` as reference behavior,
  not executed as part of the capture.

The boundary excludes the Containerfile text generators,
the image runners,
real Cargo metadata,
real vendoring,
downloading the pinned `cargo-nextest` archive,
container starts and mutation campaigns.

## Host and guest boundary

The host side holds the disposable fixture roots,
the normalized paths and the recorded Cargo command arguments and working directory.
The guest side holds the literal image paths,
such as `/work/vendor`,
`/usr/local/bin/cargo-nextest` and `/work/package`.

## Fixture groups

- `entries.json`:
  the subject,
  path and wrapper crate lists,
  and every source and destination entry for a synthetic context.
- `copies.json`:
  cases for `copySnapshotEntries`,
  `copyWrapperSnapshot`,
  `copySourceSnapshot` and `copyEndToEndSnapshot`.
  Success cases record the resulting tree with kind,
  permission bits,
  exact text for regular files and link targets for symbolic links.
  Rejection cases record the error name and exact sentence,
  and either the resulting tree or sorted copied paths.
  The copied tree proves stable manifests are byte-identical,
  modes are preserved,
  a relative `uses` link stays verbatim and resolves inside the snapshot,
  an outside link is not followed,
  a broken link is preserved,
  and existing files and directories follow the captured overwrite and merge rules.
  The source snapshot cases prove root files resolve from the working directory,
  the current settings name wins over the earlier name,
  the earlier name is used when only it exists,
  and the missing settings path is rejected.
- `scanner.json`:
  recorded fake Cargo responses for default and custom manifest,
  vendor and configuration names,
  the mapping rewrite to `/work/vendor`,
  the missing mapping refusal,
  a nonzero Cargo exit refusal and a Cargo start refusal.
  Each case records the exact argument array,
  the invoking working directory and the context tree.
- `nextest.json`:
  the pinned version,
  copy lines and four refused runs:
  a failed download status,
  a checksum mismatch,
  a stale cached archive that triggers a new download,
  and a fetch that throws.
  The cache and context trees show nothing was extracted or written on refusal.
- `layered.json`:
  the image root constants,
  the prelude and hostile shell word vectors,
  one success case for dependency stand-ins with lib,
  rlib,
  binary,
  test,
  example and custom-build targets,
  and rejections for a target outside its crate,
  an unsupported target kind,
  malformed metadata shapes,
  Cargo failure and Cargo start failure.

## Normalizations

- Every disposable case root is recorded as `<root>`.
  No other part of a path or sentence is changed.
- Object keys are sorted in every recorded JSON document.
  Arrays keep the order the TypeScript produced.
- Each case ran twice in separate disposable folders.
  `diff -r` over the two output folders reported no difference.
- Permission bits are recorded as three-digit octal strings for directories and files.
  Symbolic links record their stored target text,
  which is the security-relevant value.
- File text is recorded only for the UTF-8 fixture files.
- The case working directory of Cargo is recorded relative to `<root>`.
  The TypeScript capture placed `copySourceSnapshot` in the package directory
  `<root>/package/git-policy/cli`,
  which is the directory where the relative root entries resolve to `<root>`.
- No timing,
  temporary host path,
  host name,
  user,
  process id or machine identifier appears.

## Limitations and gaps

- The capture helper is not committed (`SCR`,
  `NMJ`).
  The corpus and `index.json` are the durable oracle.
- The `copyNextest` download uses an inert fake `fetch` and no network.
  The successful download and extraction path needs the pinned release archive,
  which was not downloaded,
  so it has no TypeScript fixture case.
- The successful `vendorLockedDependencies` case uses a fake Cargo response.
  No real Cargo vendoring or Cargo cache was read.
- The layered build uses fake `cargo metadata` responses.
  It does not compile a stand-in tree or run a real Cargo command.
- Multi-crate dependency stand-ins are not separately captured,
  because the recorded fake Cargo program answers one fixed response.
- Copying a destination that traverses an existing symbolic link is not captured.
  The TypeScript follows that link,
  and the Rust port keeps the captured behavior for ordinary destinations.
- `writeDependencyStubs` has no case for a Cargo metadata start that emits a signal.
- Node's JSON parse syntax error text is not captured.
- No container was built,
  no image was pulled,
  no campaign ran and no benchmark ran.

## Reproduction

See `REPRODUCE.md` for the capture steps and the Rust replay command.
The committed suite files and `index.json` are the exact two-run capture.
