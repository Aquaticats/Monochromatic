// Moving the files an archive command fetched out of the checkout and into its build folder.

import {
  join,
} from 'node:path';

import {
  ZFS_ADD_TESTS_ARCHIVE_NAME,
} from './fixture.build-the-zfs-add-tests-outside-the-guest.ts';
import {
  host,
} from './host-commands.ts';
import {
  ZFS_MODULE_ARCHIVE_FILE_NAME,
  ZFS_MODULE_INFO_FILE_NAME,
} from './storing-the-openzfs-module-of-a-rented-guest.ts';

//region Constants

/**
 The pulled list JSON name in the guest and in the build folder.
 */
export const PULLED_LIST_JSON = 'add-tests-list.json';

/**
 The name the pulled nextest runner has in the checkout before it is moved into the build folder.
 */
export const PULLED_NEXTEST_NAME = 'add-tests-cargo-nextest';

/**
 The name the pulled workspace manifest has in the checkout before it is moved into the build folder.
 */
export const PULLED_MANIFEST_NAME = 'add-tests-Cargo.toml';

/**
 The name the pulled nextest config has in the checkout before it is moved into the build folder.
 */
export const PULLED_CONFIG_NAME = 'add-tests-nextest.toml';

/**
 Every basename `mvm run-commit --pull` writes into the caller's working folder before this module moves it into the
 build folder.
 */
export const PULLED_ADD_TESTS_FILE_NAMES: readonly string[] = [
  ZFS_ADD_TESTS_ARCHIVE_NAME,
  PULLED_NEXTEST_NAME,
  PULLED_MANIFEST_NAME,
  PULLED_CONFIG_NAME,
  PULLED_LIST_JSON,
  ZFS_MODULE_ARCHIVE_FILE_NAME,
  ZFS_MODULE_INFO_FILE_NAME,
];

//endregion Constants

//region Moving the files

/**
 The script that moves each named file into the build folder, skipping one that is absent.

 Passed as positional arguments so no path is parsed as script syntax.
 */
const MOVE_FETCHED_FILES_SCRIPT = 'const { existsSync, copyFileSync, unlinkSync, } = await import("node:fs"); const { basename, join, } = await import("node:path"); const [directory, ...sources] = process.argv.slice(1); for (const source of sources) { if (!existsSync(source)) continue; copyFileSync(source, join(directory, basename(source))); unlinkSync(source); }';

/**
 The log name one fetched-file move writes.
 */
const MOVE_FETCHED_FILES_LOG = 'move-fetched-add-tests-files.log';

/**
 Move every fetched archive file out of the checkout root into the build folder, synchronously so a signal can too.

 `mvm run-commit --pull` writes each guest file into the caller's working folder under its basename
 (`package/mvm/cli/src/backend/run-commit/run-commit-results.ts:5-6`, `:78`), and that folder is the checkout, so the
 files are moved before another step can see a dirty tree and also from the suite's signal handler.
 The `host` runner is the same one the suite's signal handler destroys machines through.

 @param logDirectory - the suite's log folder for the move's log

 @param wrapperCrate - the checkout `mvm run-commit` ran in

 @param buildDirectory - the suite's build folder the files belong in

 @example
 ```ts
 await moveFetchedAddTestsFiles({ logDirectory: '/logs', wrapperCrate: '/repo', buildDirectory: '/logs/add-tests-build' });
 ```
 */
export async function moveFetchedAddTestsFiles({
  logDirectory,
  wrapperCrate,
  buildDirectory,
}: {
  readonly logDirectory: string;
  readonly wrapperCrate: string;
  readonly buildDirectory: string;
},): Promise<void> {
  await host({
    options: { logDir: logDirectory, },
    command: process.execPath,
    args: [
      '--input-type=module',
      '-e',
      MOVE_FETCHED_FILES_SCRIPT,
      buildDirectory,
      ...PULLED_ADD_TESTS_FILE_NAMES.map(function sourceOf(name: string,): string {
        return join(
          wrapperCrate,
          name,
        );
      },),
    ],
    log: MOVE_FETCHED_FILES_LOG,
    duringStop: true,
  },);
}

//endregion Moving the files
