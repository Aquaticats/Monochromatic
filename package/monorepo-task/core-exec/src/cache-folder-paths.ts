/**
 The names of the checkout's `.cache` folders and daily-update state files, after step two of issue 7025 retired the
 older names.

 @module
 */

//region The toolchain folders

/**
 The folder `chromapm install` writes the exposure links into.
 */
export const TOOLCHAIN_BIN_FOLDER: string = '.cache/chromapm-bin';

/**
 The folder `chromapm install` writes the launchers and their records into.
 */
export const TOOLCHAIN_LAUNCHERS_FOLDER: string = '.cache/chromapm-launchers';

/**
 The exposure link of `chromapm`, relative to the repository root.
 */
export const TOOLCHAIN_BIN_LINK: string = `${TOOLCHAIN_BIN_FOLDER}/chromapm`;

//endregion The toolchain folders

//region The daily update's state files

/**
 The file that records the dependency holds of the daily update.
 */
export const DEPENDENCY_HOLDS_FILE: string = '.cache/chromapm-daily-update-holds.json';

/**
 The file that keeps the issues an earlier run could not publish.
 */
export const PENDING_ISSUES_PATH: string = '.cache/chromapm-daily-update-pending-issues.json';

/**
 The file that keeps what an earlier run read of GitHub's checks: the packages each check found red and the commits of
 the update that no result includes yet.

 It is not the `chromapm-daily-update-failed-packages.json` of the updates that checked packages on this computer, which
 holds another shape and may still lie in a checkout.
 */
export const GITHUB_CHECKS_STATE_PATH: string = '.cache/chromapm-daily-update-github-checks.json';

/**
 The run lock of the daily update.
 */
export const DAILY_UPDATE_LOCK_FILE: string = '.cache/chromapm-daily-update.lock';

//endregion The daily update's state files
