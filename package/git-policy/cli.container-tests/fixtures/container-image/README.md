# Container image reference fixtures

## Boundary and revision

These fixtures capture the pure TypeScript behavior of the container image build area for issue 6360.
The captured source revision is `4f99689a7756fec443314b6917628f6f9f565143`.
`index.json` records each source file with its SHA-256 digest and each fixture file with its digest and size.

The boundary covers these sources:

- `package/git-policy/cli/bin/build-git-test-image.ts` inputs and the option parser it calls.
- `package/git-policy/cli/bin/container-limits.ts` and its shared implementation in
  `package/mutation-test/cli-cargo-mutants/src/container-limits.ts`.
- `package/container-limit/core/src/index.ts` and its disk-weight modules.
- `package/git-policy/cli/bin/native-gate-container-limits.ts`.
- `package/git-policy/cli/bin/native-test-base.ts` and
  `package/git-policy/cli/bin/native-test-base-the-base-image.ts`.
- `package/test-harness/core-matrix/src/locked-rust-toolchain.ts`.
- `package/git-policy/cli/bin/native-test-containerfile.ts` and
  `package/git-policy/cli/bin/native-layered-build.ts`.
- `package/git-policy/cli/bin/native-test-settings-file.ts`.
- `package/git-policy/cli/bin/native-fuzz-base-image.ts`.
- The captured Containerfile,
  lock and download inputs under `inputs/`.

Each case file names its `suite`,
its side of the boundary and its input records.
`inputs/` holds byte-identical copies of the tracked Containerfile,
lock and download files the functions read.

## Host and guest boundary

Host side values are option parsing,
container limit arguments and the image tag hash.
Host side values also include normalized host paths,
the settings file lookup and the podman CLI arguments.
The guest side holds the Containerfile text and the paths inside the built image.
Guest paths such as `/work`,
`/work/package`,
`/opt/tester-home`,
`/opt/rustup` and `/control` stay
exactly as the source spells them.
Guest paths under `/var/cache/pacman/pkg` and `/usr/share/man` stay exactly as the source spells them.
Guest commands such as `pacman --query`,
`/usr/bin/git --version` and `rustc --version` stay on the guest side.
`cargo nextest` stays on the guest side as well.
`containerfile/generated-containerfile-inputs.json` names `imageRootDirectory` as the host build context and
`imagePackageRoot` as the guest path.
`base/host-constants.json` records the host path constants and keeps `PODMAN_BUILD_TEMP_DIRECTORY` as the
host build environment.

## Fixture groups

- `limits/parser-cases.json`:
  accepted and rejected `parseContainerLimitOptions` cases,
  including the `build-git-test-image` option shape.
- `limits/arguments-and-values.json`:
  defaults,
  `memoryBytes`,
  quota,
  jobs and argument arrays,
  plus deterministic disk-weight vectors.
- `limits/gate-limits.json`:
  gate constants,
  process counts,
  `gateLimitsFrom` and `buildMemoryLine`,
  plus `gateContainerBounds`.
- `base/host-constants.json`:
  repositories,
  build argument names,
  normalized host paths and the host build
  environment.
- `base/tag-vectors.json`:
  `testBaseTag` behavior for image ID,
  Containerfile text,
  build arguments and the
  captured input files.
- `base/lock-toolchain.json`:
  `lockedRustToolchainFromText` accepted and rejected lock texts.
- `base/base-name-validation.json`:
  base image name and Containerfile base rules,
  including missing and pinned
  forms.
- `containerfile/generated-test-containerfile.txt`:
  generated guest Containerfile text for the captured
  repository settings and two compile jobs.
- `containerfile/generated-test-containerfile-alt.txt`:
  the same generator with an earlier settings name and
  one compile job.
- `containerfile/generated-containerfile-inputs.json`:
  generator inputs and captured constants.
- `containerfile/layered-build-vectors.json`:
  `builderPreludeLines` and `touchedCargoRun` generated guest
  instruction text.
- `containerfile/settings-file-cases.json`:
  current,
  earlier,
  missing and both settings files.

## Normalizations

- Exported host absolute paths in `base/host-constants.json` are converted with posix
  `path.relative(repositoryRoot, value)`.
- The probe fails if a normalized host path escapes the repository root.
- Wrapper `diskWeightArguments`,
  `runLimitArguments` and `gateContainerBounds` calls run with
  `CONTAINER_LIMIT_DISK_WEIGHT=off`.
- The wrapper reads host cgroup support without an injection parameter,
  so the switch removes host variation.
- On the capture host the default wrapper without the switch returned `--blkio-weight=10` and
  `--cgroup-conf=io.weight=10`.
- Core `containerLimitArguments` and `diskWeightArguments` vectors pass explicit `environment` and
  `controlGroupRoot` values.
- The `NO_PROBLEM` symbol is recorded as `{"accepted": true}`;
  rejected rules keep their exact sentence.
- An absent `raised` value from `gateLimitsFrom` is recorded as `null`.
- The engine `JSON.parse` error suffix after `is not JSON: ` is recorded as `<JSON.parse error>`.
- Fixed synthetic 64-hex image IDs replace any pulled image ID;
  no host pull is recorded.
- Disposable settings directory paths are not recorded;
  only logical file names and the returned file name
  are fixtures.
- No timings,
  temporary paths,
  host names,
  addresses or machine identifiers appear in the fixtures.

## Limitations and gaps

- `bin/build-git-test-image.ts` exports no functions.
- Its extra argument refusal,
  package count check,
  Git version check and nightly compiler check are inline
  behavior and are not captured.
- Its `result.json` text and final console line are inline behavior and are not captured.
- `bin/native-test-base.ts` pulls,
  builds,
  file reads and lock searches are impure and are not captured.
- Missing Containerfile,
  lock or download file errors and pull or build failures have no pure function to
  capture.
- `pullCachyosLatest` and `localImageIds` read host CPU and podman state and are gaps.
- `bin/native-verification-process.ts` cleanup,
  deadlines,
  capture overflow and environment merging are gaps.
- Wrapper disk-weight calls depend on host cgroups and are captured only with the documented switch off.
- The base Containerfile helpers `rustToolchainProblems` and `installedPackages` are private test helpers
  and are not exported.
- No live pull,
  image build,
  container run,
  machine change,
  benchmark or mutation was performed.

## Reproduction

See `REPRODUCE.md` for the exact verification command.
All checks were run twice into separate disposable directories and byte compared with no differences.
