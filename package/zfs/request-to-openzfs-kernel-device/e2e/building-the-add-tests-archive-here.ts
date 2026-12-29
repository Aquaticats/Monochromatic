// Building the add tests archive and its list on this Ubuntu machine.

import {
  chmod,
  mkdir,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';

import {
  ZFS_ADD_TESTS_ARCHIVE_NAME,
  ZFS_ADD_TESTS_BUILD_TIMEOUT_MS,
  ZFS_ADD_TESTS_NEXTEST_NAME,
  ZFS_ADD_TESTS_WORKSPACE_NAME,
  requireCompleteZfsAddTestsBuild,
} from './fixture.build-the-zfs-add-tests-outside-the-guest.ts';
import {
  PULLED_LIST_JSON,
} from './moving-the-fetched-add-tests-files.ts';
import {
  host,
} from './host-commands.ts';
import {
  addSuiteLibraryListFilterset,
  addSuiteListFilterset,
} from './the-add-suite-selected-modules.ts';
import {
  shellQuote,
} from './the-command-a-guest-is-sent.ts';
import {
  ADD_TESTS_CRATE_FOLDER,
} from './the-step-10-arm-paths.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';

//region Constants

/**
 The mode the nextest runner copied into the build folder is given.
 */
const NEXTEST_RUNNER_MODE = 0o755;

//endregion Constants

//region Making the archive

/**
 The shell line that names Cargo's target folder: the one the job already has, or `target` beside the crate.

 The shell fills it in, so its dollar sign reaches the shell bare; with a backslash before it, Cargo gets the words of
 the line as a path.

 @example
 ```ts
 THE_TARGET_FOLDER_LINE.startsWith('export CARGO_TARGET_DIR='); // true
 ```
 */
export const THE_TARGET_FOLDER_LINE = `export CARGO_TARGET_DIR="\${CARGO_TARGET_DIR:-target}"`;

/**
 One archive build's step name, Cargo target selection, list filterset, log name and finished sentence.

 */
type ArchiveBuildRequest = {
  readonly options: Options;
  readonly stepName: string;
  readonly targets: string;
  readonly listFilterset: string;
  readonly logName: string;
  readonly finished: string;
};

/**
 Build the nextest archive and its test list on this machine for one test program.

 @param request - the step's selection, filterset and log name

 @throws Error when no build folder is named or the build or list fails

 @example
 ```ts
 await buildAnArchiveHere({ options, stepName: 'zfs-add-archive', targets: '--test native_binary', listFilterset: addSuiteListFilterset(), logName: 'zfs-add-archive.log', finished: 'zfs add archive: built and listed the add tests archive' });
 ```
 */
async function buildAnArchiveHere(request: ArchiveBuildRequest,): Promise<void> {
  /**
   The step's selection, filterset, log name and finished sentence.
   */
  const {
    options,
    stepName,
    targets,
    listFilterset,
    logName,
    finished,
  } = request;
  if (options.addTestsBuildDir === undefined)
    throw new Error(`step '${stepName}' needs --add-tests-build-dir <directory>`,);
  /**
   Where the archive, its list and the local nextest copy are written by this GitHub job.
   */
  const buildDirectory = resolve(options.addTestsBuildDir,);
  /**
   The wrapper crate this job builds the archive from, so the archive matches the checked-out commit.
   */
  const crateDirectory = join(
    resolve(options.wrapperCrate,),
    ADD_TESTS_CRATE_FOLDER,
  );
  /**
   The stripped workspace the staged archive needs, because the archive carries no repository config.
   */
  const workspaceDirectory = join(
    buildDirectory,
    ZFS_ADD_TESTS_WORKSPACE_NAME,
  );
  await mkdir(
    join(
      workspaceDirectory,
      '.config',
    ),
    { recursive: true, },
  );
  /**
   The nextest archive the shares download and unpack, named so the build and the upload agree.
   */
  const archivePath = join(
    buildDirectory,
    ZFS_ADD_TESTS_ARCHIVE_NAME,
  );
  /**
   The JSON test list the plan step reads to divide the suite, written by the same run that built the archive.
   */
  const listPath = join(
    buildDirectory,
    PULLED_LIST_JSON,
  );
  /**
   The pinned nextest runner copied beside the archive, so shares run the version the lock records.
   */
  const nextestPath = join(
    buildDirectory,
    ZFS_ADD_TESTS_NEXTEST_NAME,
  );
  /**
   The shell whose steps build the archive from the crate folder, kept as one text so its log reads in order.
   */
  const script = [
    'set -eu',
    THE_TARGET_FOLDER_LINE,
    `rm --force ${shellQuote(archivePath,)}`,
    `cargo nextest archive --release --locked --features test-only-switches ${targets} --archive-file ${shellQuote(archivePath,)}`,
    `cargo nextest list --release --locked --features test-only-switches ${targets} --run-ignored all --filterset ${shellQuote(listFilterset,)} --message-format json > ${shellQuote(listPath,)}`,
    `cp "$(command -v cargo-nextest)" ${shellQuote(nextestPath,)}`,
    `cp Cargo.toml ${shellQuote(join(
      workspaceDirectory,
      'Cargo.toml',
    ),)}`,
    `cp .config/nextest.toml ${shellQuote(join(
      workspaceDirectory,
      '.config',
      'nextest.toml',
    ),)}`,
  ].join('\n',);
  await host({
    options,
    command: 'sh',
    args: [
      '-ec',
      script,
    ],
    log: logName,
    timeoutMs: ZFS_ADD_TESTS_BUILD_TIMEOUT_MS,
    workingFolder: crateDirectory,
  },);
  await chmod(
    nextestPath,
    NEXTEST_RUNNER_MODE,
  );
  await requireCompleteZfsAddTestsBuild(buildDirectory,);
  console.log(`${finished} into ${buildDirectory}`,);
}

/**
 Build the nextest archive and its test list for the present native_binary program on this machine.

 The archive and list hold the present add suite only, as before the removal-lineage library arms joined.

 @param options - run options naming the build folder and the wrapper checkout

 @throws Error when no build folder is named or the build or list fails

 @example
 ```ts
 await buildAddTestsArchiveHere(options);
 ```
 */
export async function buildAddTestsArchiveHere(options: Options,): Promise<void> {
  await buildAnArchiveHere({
    options,
    stepName: 'zfs-add-archive',
    targets: '--test native_binary',
    listFilterset: addSuiteListFilterset(),
    logName: 'zfs-add-archive.log',
    finished: 'zfs add archive: built and listed the add tests archive',
  },);
}

/**
 Build the nextest archive and its test list for the removal-lineage library arms on this machine.

 The archive and list hold the library test program only, so it is built in a job of its own.

 @param options - run options naming the build folder and the wrapper checkout

 @throws Error when no build folder is named or the build or list fails

 @example
 ```ts
 await buildLibraryTestsArchiveHere(options);
 ```
 */
export async function buildLibraryTestsArchiveHere(options: Options,): Promise<void> {
  await buildAnArchiveHere({
    options,
    stepName: 'zfs-add-library-archive',
    targets: '--lib',
    listFilterset: addSuiteLibraryListFilterset(),
    logName: 'zfs-add-library-archive.log',
    finished: 'zfs add library archive: built and listed the library tests archive',
  },);
}

//endregion Making the archive
