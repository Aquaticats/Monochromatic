# `@monochromatic-dev/test-container-core`

Shared TypeScript helpers for verification runners that start containers and commands.

Status:
unapproved and non-final.

The package holds the command runner and its deadline stop,
the scratch directory helper,
the nextest snapshot copier,
and the gate and fuzz base image modules that moved here from the Git wrapper's TypeScript.

## Exports

Import the TypeScript source with the `/ts/` subpath and the file name, such as
`@monochromatic-dev/test-container-core/ts/native-test-base.ts`.
The file names keep the `native-` prefix the Git wrapper used,
so current wrapper tests and documents that name them stay accurate.

- `native-verification-process.ts`:
  `runCommand`, `startCommand`, `runStartedCommand`, `podmanBuildEnvironment`,
  `NativeVerificationError`, `CommandStoppedAtItsDeadlineError` and the captured-stream types.
- `command-deadline.ts` and `process-group-stop.ts`:
  `stopAtDeadline`, `stoppedGraceMilliseconds` and `stopProcessGroup`.
- `native-container-scratch.ts`:
  `nativeScratchBase` and `createNativeContext`.
- `native-nextest-snapshot.ts`:
  `nextestVersion`, `nextestCopyLines` and `copyNextest`.
- `native-fuzz-base-image.ts`:
  the CachyOS base image resolver, pull and naming rules for fuzz Containerfiles.
- `native-test-base-the-base-image.ts` and `native-test-base.ts`:
  the gate and end-to-end base image paths, tags and builders.
  The gate Containerfile, end-to-end Containerfile and browserslist download program
  remain in `package/git-policy/cli`,
  and the modules resolve their paths there while those files stay in the wrapper.
The kernel source preparation helper now lives in
`package/zfs/request-to-openzfs-kernel-device/e2e/linux-kernel-source-modules-for-a-running-release.ts`
because the ZFS guest preparation and the wrapper's machine preparation are its callers.

`native-test-base.ts` takes the Podman limit options from
`@monochromatic-dev/mutation-test-cli-cargo-mutants/ts/container-limits.ts`,
the one copy of the container limits.

## Verification

`pants --no-pantsd export-codegen //package/test-container/core:test.unit` runs the unit tests.
`pants --no-pantsd export-codegen //package/test-container/core:lint.types` type-checks them.
`pants --no-pantsd export-codegen //package/test-container/core:lint.oxlint` lints them.
The package was split out of `package/git-policy/cli/bin` so every consumer imports it by package name.
