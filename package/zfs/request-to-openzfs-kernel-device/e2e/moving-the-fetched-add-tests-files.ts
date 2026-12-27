// Moving the files an archive command fetched out of the checkout and into its build folder.

import {
  copyFileSync,
  existsSync,
  rmSync,
} from 'node:fs';
import {
  join,
} from 'node:path';

import {
  ZFS_ADD_TESTS_ARCHIVE_NAME,
} from './fixture.build-the-zfs-add-tests-outside-the-guest.ts';

//region Constants

/**
 The pulled list JSON name in the guest and in the build folder.
 */
const PULLED_LIST_JSON = 'add-tests-list.json';

/**
 The name the pulled nextest runner has in the checkout before it is moved into the build folder.
 */
const PULLED_NEXTEST_NAME = 'add-tests-cargo-nextest';

/**
 The name the pulled workspace manifest has in the checkout before it is moved into the build folder.
 */
const PULLED_MANIFEST_NAME = 'add-tests-Cargo.toml';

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
];

//endregion Constants

//region Moving the files

/**
 Move every fetched archive file out of the checkout root into the build folder, synchronously so a signal can too.

 `mvm run-commit --pull` writes each guest file into the caller's working folder under its basename
 (`package/mvm/cli/src/backend/run-commit/run-commit-results.ts:5-6`, `:78`), and that folder is the checkout, so the
 files are moved before another step can see a dirty tree and also from the suite's signal handler.

 @param wrapperCrate - the checkout `mvm run-commit` ran in

 @param buildDirectory - the suite's build folder the files belong in
 */
export function moveFetchedAddTestsFiles({
  wrapperCrate,
  buildDirectory,
}: {
  readonly wrapperCrate: string;
  readonly buildDirectory: string;
},): void {
  for (const name of PULLED_ADD_TESTS_FILE_NAMES) {
    /**
     The path `mvm` wrote the pulled file to in the checkout.
     */
    const source = join(
      wrapperCrate,
      name,
    );
    if (!existsSync(source,))
      continue;
    copyFileSync(
      source,
      join(
        buildDirectory,
        name,
      ),
    );
    rmSync(
      source,
      { force: true, },
    );
  }
}

//endregion Moving the files
