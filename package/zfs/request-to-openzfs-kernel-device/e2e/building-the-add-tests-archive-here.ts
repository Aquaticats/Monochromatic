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
  const buildDirectory = resolve(options.addTestsBuildDir,);
  const crateDirectory = join(
    resolve(options.wrapperCrate,),
    ADD_TESTS_CRATE_FOLDER,
  );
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
  const archivePath = join(
    buildDirectory,
    ZFS_ADD_TESTS_ARCHIVE_NAME,
  );
  const listPath = join(
    buildDirectory,
    PULLED_LIST_JSON,
  );
  const nextestPath = join(
    buildDirectory,
    ZFS_ADD_TESTS_NEXTEST_NAME,
  );
  const script = [
    'set -eu',
    'export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-target}"',
    `rm --force ${shellQuote(archivePath,)}`,
    `cargo nextest archive --release --locked --features test-only-switches --test native_binary --archive-file ${shellQuote(archivePath,)}`,
    `cargo nextest list --release --locked --features test-only-switches --test native_binary --run-ignored all --filterset 'test(zfs_add_guest::)' --message-format json > ${shellQuote(listPath,)}`,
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
  host({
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
  requireCompleteZfsAddTestsBuild(buildDirectory,);
  console.log(`zfs add archive: built and listed the add tests archive into ${buildDirectory}`,);
}

//endregion Making the archive
