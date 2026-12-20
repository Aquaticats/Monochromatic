/**
 Containerfile text of the gate's test image: one test stage whose compile is
 split into layers, so later runs rebuild only the layer a change reaches.

 The test stage orders its layers from the input that changes least to the one that changes most:
 the registry dependencies (manifests, lock files and vendored sources), the path crates the wrapper links
 (the scanner and the JSONC crate), and the wrapper's own sources, the only layer a test or source edit reaches.
 Every build step costs a fixed amount on a busy host, so the stage keeps its step count low as well.
 */
import {
  imagePackageRoot,
  imageRootDirectory,
  touchedCargoRun,
  builderPreludeLines,
} from './native-layered-build.ts';
import {
  pathCrates,
  subjectCrate,
} from './native-wrapper-snapshot.ts';

/**
 Top-level directories of `package` the path-crate layer copies, one `COPY` step each: crates share
 a step when their paths share a top-level directory.

 @returns each distinct top-level directory once, in crate order
 */
function pathCrateRoots(): readonly string[] {
  return [...new Set(pathCrates.map(function topDirectory(crate) {
    return crate.split('/')[0] ?? crate;
  }))];
}

/**
 Cargo arguments that run every target of the wrapper, the image's default command, and the prefix of its compile.
 */
export const runArguments = [
  'cargo',
  'nextest',
  'run',
  '--offline',
  '--locked',
  // The controls arm their own test-only variables, so the suite runs a build that reads them: a build without this
  // feature holds no read of any `CLI_GIT_TEST_ONLY_*` variable at all
  // (doc/decision/cli-git-test-only-switches-compiled-out-of-release.md). The Clippy step below keeps its own compile
  // without the feature, so the release's shape is the one it lints, and the build layers here carry the feature so the
  // run recompiles nothing.
  '--features',
  'test-only-switches',
  '--all-targets',
  '--no-fail-fast',
  // A control that needs btrfs prints one line naming itself and the filesystem it found, then passes; that line is
  // captured output of a successful test, which nextest hides for a green run unless it is asked for. Without this the
  // gate reads as full coverage while every control that needs btrfs passed without running it.
  // See `CLI_GIT_BTRFS_ABSENT_ACKNOWLEDGED`.
  '--success-output=final',
] as const;

/**
 Options that shape how a run reports what it did, and mean nothing to a step that only compiles.
 */
const RUN_REPORTING_OPTIONS = [
  '--no-fail-fast',
  '--success-output=final',
] as const;

/**
 Cargo arguments that compile every target of the wrapper without running any. A build failure always stops the
 build, so the failure option does not apply here.
 */
const compileArguments = [
  ...runArguments.slice(1)
    .filter(function keepsBuildOption(argument) {
      // A compile step runs nothing, so the options that only shape a run's reporting are not part of it.
      return !RUN_REPORTING_OPTIONS.some(function isReportingOption(option) {
        return option === argument;
      });
    }),
  '--no-run',
] as const;

/**
 Containerfile of the test image, built without network from a content-addressed base.

 @param base - content-addressed base image ID shared by every stage

 @param jobs - parallel compile jobs the build container's CPUs allow

 @param settingsFile - name of the repository's settings file at the repository root, copied beside `clippy.toml`

 @returns the Containerfile text, ending in a newline

 @example
 ```ts
 const text = testContainerfile({ base, jobs: 2, settingsFile: 'cli-git.config.jsonc' });
 ```
 */
export function testContainerfile({
  base,
  jobs,
  settingsFile,
}: {
  readonly base: string;
  readonly jobs: number;
  readonly settingsFile: string;
},): string {
  return [
    `FROM ${base}`,
    // One environment step. A test that waits on a lock nothing releases (a mutant that never releases one) fails
    // after 20 seconds instead of waiting out the 30 minute product limit, which cargo-mutants would record as a timeout.
    ...builderPreludeLines({
      environment: [
        'HOME=/opt/tester-home',
        'CARGO_HOME=/opt/tester-home/.cargo',
        'CARGO_NET_OFFLINE=true',
        `CARGO_BUILD_JOBS=${String(jobs)}`,
        'CARGO_PROFILE_DEV_DEBUG=0',
        'CARGO_INCREMENTAL=0',
        // The gate's fixture root is a tmpfs that is never a btrfs filesystem, so the btrfs controls cannot run there.
        // They fail loudly unless the run states that this is known; with it they print one line per control that did
        // not run, which `--success-output=final` brings into the log, and `native:test:host:btrfs` runs them on
        // btrfs, setting nothing.
        'CLI_GIT_BTRFS_ABSENT_ACKNOWLEDGED=1',
        // That root is never a ZFS dataset either, so the one ZFS control that needs a real mount states the same
        // absence here; a run that believes it is on ZFS leaves it unset, and the control then fails instead of
        // passing without running.
        'CLI_GIT_ZFS_ABSENT_ACKNOWLEDGED=1',
        // Four controls mount a procfs of a PID namespace of their own, and this container's engine lays files over parts
        // of its `/proc`, so the kernel refuses that mount here (`FS_USERNS_MOUNT_RESTRICTED`). The gate's own program
        // runs exactly those four on the machine itself before this container starts
        // (`bin/native-rented-gate-pid-namespace-controls.ts`), and this states that they ran there: each prints one line
        // naming the place and passes, and `--success-output=final` brings that line into the log. Only those four names
        // are covered, so a fifth control that asks is never acknowledged and runs as it would anywhere else
        // (`package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/pid_namespace_controls_that_ran_elsewhere.rs`).
        'CLI_GIT_PID_NAMESPACE_CONTROLS_RAN_ELSEWHERE=1',
        // The base image installs the real `git-lfs`, and this says so: a control that proves the upload against the
        // real program fails rather than skipping where `PATH` finds none, so an image built without it is red
        // (`src/the_real_git_and_the_stand_ins_a_control_starts/real_git_lfs_the_run_requires.rs`).
        'CLI_GIT_REQUIRE_REAL_GIT_LFS=1',
        // The base image installs `strace`, so no acknowledgement of its absence is set here: a control that traces a
        // command under it fails when `PATH` finds none, and an image built without the tracer is then red instead of
        // green with every traced control unchecked (`package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/strace_the_controls_run_under.rs`). Setting
        // `CLI_GIT_STRACE_ABSENT_ACKNOWLEDGED` would state that the absence is known, which this image must never say.
        // Adding that program must leave every control able to run: a control that cannot run in this image fails
        // instead of passing without checking (see the four end-to-end carry controls, which hand a push lists made only
        // of their fixture's own folders).
      ].join(' '),
    }),
    // Some crate archives carry files only their owner may read, so the tester must own the vendored copy.
    // The stand-in crates, the vendored sources and the Cargo mapping arrive in one step.
    `COPY --chown=1000:1000 ${imageRootDirectory} /work`,
    `WORKDIR ${imagePackageRoot}/${subjectCrate}`,
    // nextest's default concurrency: one test per CPU the container may use. `--no-fail-fast` runs every test after a
    // failure too, so one flaky test never hides the rest; the exit status stays non-zero and nextest prints its
    // summary and the failed-test list last.
    `CMD ${JSON.stringify([...runArguments])}`,
    // Dependency layer: compiles every registry crate once, from the stand-ins. Its cache key holds no source file.
    `RUN ${JSON.stringify([
      'cargo',
      ...compileArguments
    ])}`,
    `COPY clippy.toml ${settingsFile} /work/`,
    // Path-crate layer: the scanner's build script and the matcher compile here, and again only when they change.
    ...pathCrateRoots()
      .map(function pathCrateCopy(root) {
        return `COPY --chown=1000:1000 package/${root} ${imagePackageRoot}/${root}`;
      }),
    touchedCargoRun({
      touchedPaths: pathCrates.map(function pathCrateDirectory(crate) {
        return `${imagePackageRoot}/${crate}`;
      }),
      cargoArguments: compileArguments,
    }),
    // Subject layer: the wrapper's sources, the README its tests include and the SPEC.md a control reads. The test run,
    // each planted control and each mutant then rebuild only what changed, instead of the linked scanner and its
    // dependencies every time.
    `COPY --chown=1000:1000 package/${subjectCrate} ${imagePackageRoot}/${subjectCrate}`,
    touchedCargoRun({
      touchedPaths: [
        `${imagePackageRoot}/${subjectCrate}/src`,
        `${imagePackageRoot}/${subjectCrate}/README.md`,
      ],
      cargoArguments: compileArguments,
    }),
    '',
  ].join('\n');
}
