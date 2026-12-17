/**
 The names of the checkout's `.cache` folders and daily-update state files, new and old.

 A checkout that the new chromapm release has not changed yet carries only the old names, so code that runs before
 that release is installed asks for the new name first and takes the old one when the new one is absent.

 @module
 */

//region The toolchain folders

/**
 The folder `chromapm install` writes the exposure links into.
 */
export const TOOLCHAIN_BIN_FOLDER: string = '.cache/chromapm-bin';

/**
 The older name of the exposure folder, a symbolic link to the new folder once the new chromapm has run.
 */
export const LEGACY_TOOLCHAIN_BIN_FOLDER: string = '.cache/toolchain-bin';

/**
 The folder `chromapm install` writes the launchers and their records into.
 */
export const TOOLCHAIN_LAUNCHERS_FOLDER: string = '.cache/chromapm-launchers';

/**
 The older name of the launcher folder, a symbolic link to the new folder once the new chromapm has run.
 */
export const LEGACY_TOOLCHAIN_LAUNCHERS_FOLDER: string = '.cache/toolchain-launchers';

/**
 The exposure link of `chromapm`, relative to the repository root.
 */
export const TOOLCHAIN_BIN_LINK: string = `${TOOLCHAIN_BIN_FOLDER}/chromapm`;

/**
 The older exposure link of `chromapm`, relative to the repository root.
 */
export const LEGACY_TOOLCHAIN_BIN_LINK: string = `${LEGACY_TOOLCHAIN_BIN_FOLDER}/chromapm`;

//endregion The toolchain folders

//region The daily update's state files

/**
 The file that records the dependency holds of the daily update.
 */
export const DEPENDENCY_HOLDS_FILE: string = '.cache/chromapm-daily-update-holds.json';

/**
 The older name of the dependency-holds file, read when the new file does not exist yet.
 */
export const LEGACY_DEPENDENCY_HOLDS_FILE: string = '.cache/toolchain-daily-update-holds.json';

/**
 The file that keeps the issues an earlier run could not publish.
 */
export const PENDING_ISSUES_PATH: string = '.cache/chromapm-daily-update-pending-issues.json';

/**
 The older name of the pending-issues file, read when the new file does not exist yet.
 */
export const LEGACY_PENDING_ISSUES_PATH: string = '.cache/toolchain-daily-update-pending-issues.json';

/**
 The run lock of the daily update.
 */
export const DAILY_UPDATE_LOCK_FILE: string = '.cache/chromapm-daily-update.lock';

//endregion The daily update's state files
