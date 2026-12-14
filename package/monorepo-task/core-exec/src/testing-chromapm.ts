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
} from './chromapm-lock-fetch.ts';
export {
  findProgramUnder,
  isFinishedVersion,
  listVersionNames,
  STALE_LEFTOVER_AGE_MS,
} from './chromapm-lock-folder.ts';
export { installLockedArchive, } from './chromapm-lock-install.ts';
export {
  finishLayout,
  publishStaged,
} from './chromapm-lock-publish.ts';
export {
  type ChromapmSource,
  resolveLockedChromapm,
  type ResolvedChromapm,
} from './chromapm-lock-logic.ts';
export {
  type ArchiveRow,
  checkVersionName,
  COMPLETE_MARKER,
  compareVersions,
  CURRENT_LINK_NAME,
  hostLockPlatformId,
  LOCK_FILE_NAME,
  lockFilePath,
  type LockedChromapm,
  lockPlatformId,
  CHROMAPM_TOOL_ID,
  ChromapmLockError,
  olderLockNote,
  parseVersionOutput,
  readLockedChromapm,
  TOOL_DIRECTORY_NAME,
  TOOLCHAIN_BIN_LINK,
  toolchainRootOf,
  toolchainRootsOf,
  UPGRADE_COMMAND,
} from './chromapm-lock-read.ts';
