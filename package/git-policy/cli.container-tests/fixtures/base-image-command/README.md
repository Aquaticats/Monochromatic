# Base image command reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript before the Rust port.
Open:
the Rust implementation and its nextest controls.

## Boundary and revision

These fixtures capture the behavior of the base image command group for issue 6360.
The captured source revision is `392d0f685a746ea3fcd5407dd1d0f78d623cc1c1`.
`index.json` records each source file with its SHA-256 digest and byte count,
and each fixture file with its digest and size.

The boundary covers these TypeScript sources:

- `package/git-policy/cli/bin/build-git-test-image.ts`
- `package/git-policy/cli/bin/native-test-base.ts`
- `package/git-policy/cli/bin/native-test-base-the-base-image.ts`
- `package/git-policy/cli/bin/native-test-base-download-control.ts`
- `package/git-policy/cli/bin/native-fuzz-base-image.ts`

`inputs/` holds byte-identical copies of the repository files those sources read:
the gate and end-to-end Containerfiles,
the control Containerfile,
`browserslist-data.lock.json`,
`browserslist-data-download.py`
and `chromapm.lock.json`.

## TypeScript tests and captured terms

- `package/git-policy/cli/bin/native-test-base.unit.test.ts`:
  image tags and naming rules covered here are reused from
  `fixtures/container-image` (`testBaseTag`,
  lock parsing,
  base image name rules).
  This corpus adds the operations those tests leave to integration:
  `ensureTestBase` and `ensureEndToEndBase` building or reusing a derived base,
  pull fallback with and without a local copy,
  failed build refusal,
  `localImageIds`,
  the `build-git-test-image` option refusal,
  the package count and Git version checks,
  the nightly compiler check,
  structured `result.json` evidence and final status line,
  and the download control's options,
  build and run calls and exit status.
- `package/git-policy/cli/bin/native-fuzz-base-image-deadline.unit.test.ts`:
  pull success,
  refused pull with and without a local copy,
  missing ID after a successful pull,
  a pull ended by its deadline with and without a local copy,
  and an ID read ended by its deadline.
  The child process table checks of that test are covered by the Rust controls
  with the stand-in's own process-group cleanup.
- `package/git-policy/cli/bin/native-fuzz-base-image.ts` naming rules
  (`baseImageInstructions`,
  `isABareImageId`,
  `holdsABareImageId`,
  `baseImageNameProblem`,
  `containerfileBaseProblem`,
  `refusePinnedContainerfile`) are already frozen in
  `fixtures/container-image/base/base-name-validation.json`
  and are reused rather than duplicated.

## Fixture files

- `cases/build-test-image.json`:
  the `build-git-test-image.ts` CLI run with an inert `podman` stand-in.
  Cases cover extra argument refusal,
  building an absent derived image with
  `--memory`,
  `--cpus` and `--pids-limit`,
  reusing a cached derived image,
  continuing after a failed pull when a local copy exists,
  refusing a failed pull with no local copy,
  a failed build,
  a build that leaves no image,
  wrong package count,
  an unexpected Git version line,
  a non-nightly compiler and an empty compiler answer,
  and the exact evidence JSON and final line for built and cached runs.
- `cases/base-image.json`:
  `ensureTestBase`,
  `ensureEndToEndBase`,
  `pullCachyosLatest` and `localImageIds` called directly with the stand-in.
- `cases/download-control.json`:
  the `native-test-base-download-control.ts` CLI run with the stand-in.
  Cases cover rejected extra arguments and missing or empty `--base-image`,
  an explicit base image with chosen limits,
  and a cached gate base whose control container exits nonzero.
- `cases/fuzz-base-image.json`:
  `fuzzBaseImage` with the stand-in,
  covering the success,
  pull fallback,
  missing copy,
  missing ID and deadline branches.

Each case records its inputs,
stand-in configuration,
status,
standard output,
standard error,
returned value or refusal,
recorded stand-in calls and,
where applicable,
the evidence JSON text.

## Normalizations

The capture ran each case twice in separate disposable directories
and byte compared the two outputs with no differences.

Only these normalizations were applied:

- Disposable absolute paths are written as `<repo>`,
  `<case-root>`,
  `<cwd>`,
  `<evidence>` and `<build-context>`.
- The host-resolved CachyOS image is written as `<cachyos-image>`
  and the resolver's CPU-level reason as `<resolver-reason>`,
  because the host CPU level varies.
  The stand-in matches the `<cachyos-image>` inspect key against any of the
  three allowed CachyOS latest references.
- Node's uncaught error stack and source snippet are removed from a failed CLI's
  standard error,
  keeping inherited command output before the stack and the error class and
  message in `error`.
  The download control's own nonzero exit keeps its standard error text as its
  own contract.
- The capture sets `CONTAINER_LIMIT_DISK_WEIGHT=off`,
  as the existing
  `container-image` fixture does,
  so the shared disk-weight arguments depend on no host cgroup.
- Timestamped TypeScript logger lines (`[info] ...`,
  `[warn] ...` and
  `logger notice: ...`) are omitted because their timestamps vary.
- Fuzz deadline cases compress Node timers to one hundredth of their bound.
  The refusal sentences still name the production `120000 ms` and `60000 ms`
  bounds,
  and no elapsed time is recorded.

No clock,
random source,
host name,
address,
process identifier or machine
identifier appears in the fixtures.

## Limitations and gaps

- No live image pull,
  build,
  container run or real image comparison was run.
  Those comparisons belong to the coordinating session.
- The stand-in is inert and its answers are synthetic except for the image ID
  shape;
  no claim about real Podman behavior rests on it.
- `build-git-test-image.ts` writes its temporary build context under the
  repository package;
  only its normalized `<build-context>` argument is
  recorded.
- The 64 MiB command capture overflow path is not captured.
- The TypeScript tests that inspect the text of the Containerfiles and of
  `native-test-base.ts` are not part of this runtime corpus.
- Live CachyOS resolution is normalized to one placeholder;
  the resolver's CPU level selection is exercised by unit vectors instead.

## Reproduce

Run the shell block in `REPRODUCE.md` from the repository root.
It reads only repository and fixture files,
writes disposable fixtures and the stand-in under `${HOME}/temp/agent`,
and exits zero only when every recorded case matches the TypeScript.
