# Reproducing the complete base image control fixtures

Run from the repository root at the captured revision with Node that executes TypeScript source.
The capture probes were disposable scripts outside the worktree and are not committed.
The inert `podman` stand-in and the disposable mirror live under `${HOME}/temp/agent`.

1. Base image name cases:
   import `package/git-policy/cli/bin/native-fuzz-base-image.ts` by file URL,
   evaluate every `bareImageIdCases`,
   `baseImageNameProblem`,
   `containerfileBaseProblem` and `refusePinnedContainerfile` case from
   `fixtures/container-image/base/base-name-validation.json`,
   add the RUN JSON-array bare ID,
   trailing-word and RUN bare ID cases,
   and write `base-name-validation.json` with two-space JSON and a final newline.
2. Marker lock case:
   copy the TypeScript modules read by `native-test-base.ts` into a disposable mirror
   under `package/git-policy/cli/bin`,
   link the package's `node_modules`,
   copy the two Containerfiles,
   `browserslist-data.lock.json`,
   `browserslist-data-download.py` and a `chromapm.lock.json` whose `tools.rust.version` is
   `nightly-1999-12-31-marker`,
   put an inert `podman` executable alone on `PATH`,
   set `TMPDIR=/fixture-inherited-tmp`,
   call `ensureTestBase` with an explicit CachyOS source and scripted absent-build-inspect answers,
   normalize `<root>` and `<context>`,
   and capture the returned base and calls.
   Repeat the same probe with the captured repository lock to record the baseline tag.
3. Sidecar source guard cases:
   for every `sidecar-source-guard.json` case,
   build a disposable mirror with only that case's two sidecar script folders,
   run the unmodified `native-test-base.unit.test.ts` with a closed inert `PATH`,
   and record whether it accepted (`0`) or rejected (`1`) the case.
   The planted pinned-line run fails with an AssertionError naming the planted script and line.
4. Source sentinel control:
   copy the same mirror,
   replace the toolchain interpolation in `bin/native-test-base.ts` with a date literal,
   run the unmodified TypeScript test,
   and record its failure to find `RUST_TOOLCHAIN_BUILD_ARGUMENT_NAME}=`.
5. Write the fixture files with two-space JSON and a final newline,
   and run the capture twice to compare the JSON outputs.

The Rust controls run with:

```sh
# package/git-policy/cli.container-tests/REPRODUCE.md
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- --test shared_container_base_controls
```

No Podman,
image build,
container run,
network request or live service is started by either capture or control.
