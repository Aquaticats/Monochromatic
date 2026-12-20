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
 The file that keeps the packages whose checks failed at an earlier run and the time of the last full Rust pass.
 */
export const FAILED_PACKAGES_PATH: string = '.cache/chromapm-daily-update-failed-packages.json';

/**
 The run lock of the daily update.
 */
export const DAILY_UPDATE_LOCK_FILE: string = '.cache/chromapm-daily-update.lock';

//endregion The daily update's state files
