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
 Build the nextest archive and its test list on this machine, in the checkout the commit names.

 @param options - run options naming the build folder and the wrapper checkout

 @throws Error when no build folder is named or the build or list fails

 @example
 ```ts
 await buildAddTestsArchiveHere(options);
 ```
 */
export async function buildAddTestsArchiveHere(options: Options,): Promise<void> {
  if (options.addTestsBuildDir === undefined)
    throw new Error('step \'zfs-add-archive\' needs --add-tests-build-dir <directory>',);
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
    `cargo nextest archive --release --locked --features test-only-switches --lib --test native_binary --archive-file ${shellQuote(archivePath,)}`,
    `cargo nextest list --release --locked --features test-only-switches --lib --test native_binary --run-ignored all --filterset ${shellQuote(addSuiteListFilterset(),)} --message-format json > ${shellQuote(listPath,)}`,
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
    log: 'zfs-add-archive.log',
    timeoutMs: ZFS_ADD_TESTS_BUILD_TIMEOUT_MS,
    workingFolder: crateDirectory,
  },);
  await chmod(
    nextestPath,
    NEXTEST_RUNNER_MODE,
  );
  await requireCompleteZfsAddTestsBuild(buildDirectory,);
  console.log(`zfs add archive: built and listed the add tests archive into ${buildDirectory}`,);
}

//endregion Making the archive
