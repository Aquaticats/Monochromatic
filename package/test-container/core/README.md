# `@monochromatic-dev/test-container-core`

TypeScript that checks share when they start commands and containers:
a command runner that stops at a deadline,
a scratch folder for a container's build,
the copy of nextest an image gets,
and the base images of the gate and of the fuzz runs.

## Exports

Import the TypeScript source with the `/ts/` subpath and the file name,
such as `@monochromatic-dev/test-container-core/ts/native-test-base.ts`.
- `native-verification-process.ts`:
  `runCommand`,
  `startCommand`,
  `runStartedCommand`,
  `podmanBuildEnvironment`,
  `NativeVerificationError`,
  `CommandStoppedAtItsDeadlineError` and the captured-stream types.
- `command-deadline.ts` and `process-group-stop.ts`:
  `stopAtDeadline`,
  `stoppedGraceMilliseconds` and `stopProcessGroup`.
- `native-container-scratch.ts`:
  `nativeScratchBase` and `createNativeContext`.
- `native-nextest-snapshot.ts`:
  `NextestRelease`,
  `nextestReleaseForWorkingDirectory`,
  `nextestCopyLines`,
  `copyNextest` and `downloadNextestArchive`.
  The release version,
  address and checksum come from the nearest `chromapm.lock.json` row,
  the `tools.cargo:cargo-nextest` row for `linux-x64-musl`.
- `native-fuzz-base-image.ts`:
  the CachyOS base image resolver,
  pull and naming rules for fuzz Containerfiles.
- `native-test-base-the-base-image.ts` and `native-test-base.ts`:
  the gate and end-to-end base image paths,
  tags and builders.
  The gate Containerfile,
  end-to-end Containerfile and browserslist download program remain in `package/git-policy/cli`,
  and the modules resolve their paths there while those files stay in the wrapper.

`native-test-base.ts` takes the Podman limit options from
`@monochromatic-dev/mutation-test-cli-cargo-mutants/ts/container-limits.ts`,
the one copy of the container limits.

## Verification

`pants --no-pantsd export-codegen //package/test-container/core:test.unit` runs the unit tests.
`pants --no-pantsd export-codegen //package/test-container/core:lint.types` type-checks them.
`pants --no-pantsd export-codegen //package/test-container/core:lint.oxlint` lints them.
