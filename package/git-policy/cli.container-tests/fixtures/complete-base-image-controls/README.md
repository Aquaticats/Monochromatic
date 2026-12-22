# Complete base image control reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript before any Rust test for issue 6360 was written.
Open:
the Rust integration controls and their positive-control evidence.

## Boundary and revision

The captured source revision is `950d8f712f51c6169a13efc4af46a913f14fc39c`.
`index.json` records the digest and byte count of every fixture file and the live source paths the capture read.

This corpus completes the reference evidence for
`package/git-policy/cli/bin/native-test-base.unit.test.ts`
beside `fixtures/container-image` and `fixtures/gate-checks`.

It freezes these groups:

- `base-name-validation.json`:
  the container image naming rules of `bin/native-fuzz-base-image.ts`,
  copied from the live TypeScript evaluation and extended with
  the RUN JSON-array bare image ID case that `holdsABareImageId` must accept,
  the trailing-word case it must refuse,
  and the RUN bare image ID case `containerfileBaseProblem` must refuse.
- `marker-lock-case.json`:
  `ensureTestBase` run against a disposable mirror of the repository layout whose
  `chromapm.lock.json` carries `nightly-1999-12-31-marker`,
  with inert `podman` stand-ins on a closed `PATH`.
  It records the resulting tag,
  derived image,
  every invocation and the baseline tag from the repository lock.
- `sidecar-source-guard.json`:
  cases for the source guard over both fuzz sidecar `bin` folders,
  including a planted pinned line with a bare image ID,
  a digest line,
  a `FROM` line,
  a missing shared module import and an empty folder.
  Each case records whether the current TypeScript test accepted it.
- `source-sentinels.json`:
  the source markers the TypeScript test reads from
  `package/git-policy/cli/bin/native-test-base.ts`
  and one deliberately broken control text.

## Inputs

`inputs/` holds byte-identical copies of the repository files the new cases read:

- the gate and end-to-end Containerfiles,
- `browserslist-data.lock.json`,
- `browserslist-data-download.py`,
- the mirror `chromapm.lock.json` whose Rust toolchain version is the marker value.

## Normalizations

- The disposable mirror root is written as `<root>`.
- The temporary build context folder inside the mirror is written as `<context>`.
- Inherited `TMPDIR` is `/fixture-inherited-tmp`;
  `podman build` overrides it to `/dev/shm`.
- `CONTAINER_LIMIT_DISK_WEIGHT` is `off`.
- The TypeScript sidecar source guard reports its folder with the test's relative spelling;
  the Rust walker reports repository-relative paths.
- The TypeScript source-shape test only checks two substrings;
  the Rust source sentinel also refuses a non-comment `nightly-` token.

No live image pull,
image build,
container run,
network request,
service,
guest or mutation campaign ran while capturing or porting these controls.

## Limitations and gaps

- The marker lock case drives `ensureTestBase` with scripted layers and an inert stand-in;
  no claim about real Podman behavior rests on it.
- The source sentinels over `bin/native-test-base.ts` and the two fuzz sidecar `bin` folders
  exist while those TypeScript sources live.
  When the JavaScript readers are removed,
  the native-test-base source sentinel must be replaced by the runtime marker-lock case,
  and the fuzz sidecar source guard must cover the Rust sidecar sources or generated Containerfiles instead.
- `generated_containerfiles_match_capture` in
  `tests/fuzz_command_capture_tests/fuzz_command_pure_tests.rs`
  compares only the generated `cli.fuzz` build and run Containerfile texts;
  it does not cover the linter sidecar or the source imports this fixture guards.
- The sidecar guard reads `.ts` scripts only,
  matching the TypeScript test;
  a sidecar rewritten to another extension needs the walker updated.
