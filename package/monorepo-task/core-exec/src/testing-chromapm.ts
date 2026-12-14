/**
 Built testing seam for the toolchain bootstrap: the names each era uses, the lock reader, the copy resolution and the
 installer.

 This sub-entry exists only so this package's tests exercise bundled code. Every re-exported declaration is internal and
 carries no compatibility promise. It sits beside `testing.ts` because that seam reached the file's line limit, the same
 reason `testing-build.ts` and `testing-music-player-release.ts` exist.

 @module
 */

export {
  downloadBytes,
  sha256Hex,
  VERSION_TIMEOUT_MS,
  type VersionAnswer,
  versionOf,
} from './mpm-shadow-lock-fetch.ts';
export {
  findProgramUnder,
  isFinishedVersion,
  listVersionNames,
  STALE_LEFTOVER_AGE_MS,
} from './mpm-shadow-lock-folder.ts';
export { installLockedArchive, } from './mpm-shadow-lock-install.ts';
export {
  CURRENT_LINK_NAME,
  LAYOUTS,
  LEGACY_LAYOUT,
  LEGACY_LOCK_FILE_NAME,
  LEGACY_PLAN_FILE_NAME,
  LEGACY_PROGRAM_NAME,
  LEGACY_TOOLCHAIN_BIN_LINK,
  layoutsPresentIn,
  LOCK_FILE_NAME,
  PLAN_FILE_NAME,
  PRIMARY_LAYOUT,
  PROGRAM_NAME,
  TOOLCHAIN_BIN_LINK,
  type ToolchainLayout,
  UPGRADE_COMMAND,
  upgradeCommandOf,
} from './mpm-shadow-lock-layout.ts';
export {
  type ChromapmSource,
  resolveLockedChromapm,
  type ResolvedChromapm,
} from './mpm-shadow-lock-logic.ts';
export {
  finishLayout,
  publishStaged,
} from './mpm-shadow-lock-publish.ts';
export {
  type ArchiveRow,
  checkVersionName,
  ChromapmLockError,
  compareVersions,
  hostLockPlatformId,
  lockFilePath,
  type LockedChromapm,
  lockPlatformId,
  olderLockNote,
  parseVersionOutput,
  readLockedChromapm,
  toolchainRootOf,
  toolchainRootsOf,
} from './mpm-shadow-lock-read.ts';
