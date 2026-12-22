# Gate live build reference corpus

This directory holds the deterministic TypeScript reference corpus for the
live image build path of `package/git-policy/cli/bin/test-native-container.ts`
for issue 6360.

The captured source tree was at commit `ed8b96805ecc855b16cfc8b14467d8f2feaca7a6`.
`index.json` records every captured TypeScript source with its byte count and
SHA-256 digest,
every fixture file with its digest and size,
and the case count
of each fixture.

## Boundary

The boundary starts at the image tag choice and the pre-build image store
listing,
continues through the build context,
the dependency stand-ins,
the vendoring command,
the generated Containerfile,
the `podman build`,
the `podman image inspect`,
and ends after the replaced-image cleanup.

The covered sources are:

- `package/git-policy/cli/bin/test-native-container.ts`.
- `package/git-policy/cli/bin/native-gate-image-tag.ts`.
- `package/git-policy/cli/bin/native-image-retention.ts`.
- `package/git-policy/cli/bin/native-gate-replaced-image.ts`.
- `package/git-policy/cli/bin/native-container-scratch.ts`.
- `package/git-policy/cli/bin/native-test-snapshot.ts`.
- `package/git-policy/cli/bin/native-layered-build.ts`.
- `package/git-policy/cli/bin/native-scanner-snapshot.ts`.
- `package/git-policy/cli/bin/native-test-containerfile.ts`.
- `package/git-policy/cli/bin/native-test-settings-file.ts`.
- `package/git-policy/cli/bin/native-verification-process.ts`.
- `package/git-policy/cli/bin/native-wrapper-snapshot.ts`.
- `package/git-policy/cli/bin/container-limits.ts`.
- `package/git-policy/cli/bin/native-gate-container-limits.ts`.

The base image derivation,
the sidecar lock checks,
the container run pairing,
the CLI entry point and the evidence directory are outside this boundary and
belong to other groups.

## Fixture groups

- `tag.json`:
  `gateImageTagOf` and the resulting test image name for an unset
  variable,
  a custom tag and an empty tag.
- `replaced-image.json`:
  `removeReplacedImage` over an isolated `podman`
  stand-in,
  covering removed,
  kept,
  reused,
  empty and start-failure cases.
- `settings.json`:
  `repositorySettingsFileName` over disposable roots holding
  the current file,
  the earlier file,
  both files or neither.
- `steps.json`:
  dependency stand-in and vendoring refusals,
  including malformed metadata shapes,
  an outside target,
  an unknown kind,
  a nonzero Cargo exit and
  a Cargo start failure.
- `live-path.json`:
  the assembled path over the recorded snapshot template and
  isolated `cargo` and `podman` stand-ins,
  covering successful builds,
  a kept replaced image,
  a reused tag and each failure branch up to the cleanup.

## Normalization limits

- Temporary build context paths are recorded as `<CONTEXT>`.
- Disposable scratch and work roots are recorded as `<WORK>`,
  `<ROOT>` and `<CONTEXT_PARENT>`.
- Concurrent `cargo metadata` invocations issued by `Promise.all` are recorded
  in wrapper crate order,
  because the original implementation does not promise
  an arrival order between them.
- The stand-in programs are inert native fixtures that only record calls and
  replay recorded outputs.
- No host path,
  host name,
  address,
  timing,
  random identifier or process
  environment beyond the single `GIT_POLICY_NATIVE_IMAGE_TAG` value appears in
  the fixtures.
- The recorded snapshot template copies the tracked wrapper crates from the
  checkout,
  so the stub tree and Containerfile text reflect the captured
  source revision.

## Reproduction

The capture ran against the TypeScript tree at the recorded revision with Node
and disposable folders under `$HOME/temp/agent`:

1. Create two independent scratch roots and two independent output folders.
2. For each run,
   install inert `cargo` and `podman` stand-ins in a disposable
   `fake-bin` folder,
   set `PATH` to that folder and set only
   `GIT_POLICY_NATIVE_IMAGE_TAG` per tag case.
3. Replay the tag,
   settings,
   replaced-image,
   step and assembled path cases with
   the TypeScript functions.
4. Compare both output folders with `diff -r`.
5. The two complete runs were byte identical after the concurrent metadata
   order was replaced by the wrapper crate order.

The TypeScript capture generator was kept in scratch and is not committed.

## Limitations

- No real image build,
  real Cargo vendoring,
  real image prune or real Podman
  call was made.
- The successful `podman build` and `podman image inspect` paths replay
  recorded stand-in outputs and do not compile any crate.
- The base image authority,
  sidecar lock check and evidence manifest are
  outside this corpus.
