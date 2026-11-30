/**
 The library surface of what a start owes the Pi plugins of this repository: the built file Pi loads of each, the record of the last
 refresh, and the build that brings them up to the commit main stands at. `index.ts` re-exports it.

 @module
 */

export {
  type BuiltFilesStamp,
  type PiPluginBuiltFile,
  BUILD_TASK_OF_A_PLUGIN,
  PI_EXTENSIONS_FIELD,
  PI_PLUGIN_FOLDER_PARTS,
  PluginManifestUnreadableError,
  SOURCE_ENTRY_EXTENSION,
  builtFilesOfPluginFolder,
  lineOfAClaimThatCouldNotBeMade,
  lineOfAFailedRebuild,
  lineOfARefreshAnotherStartIsDoing,
  lineOfARefreshThatStopped,
  lineOfAnUnreadableManifest,
  lineOfAnUnreadableRecord,
  linesOfTheFilesRebuilt,
  readsAsBuiltFilesStamp,
  stampIsCurrentFor,
} from './built-files-of-the-pi-plugins.ts';
export {
  CLAIM_FILE_NAME,
  CLAIM_WAIT_SECONDS,
  REFRESH_FOLDER_NAME,
  STAMP_FILE_NAME,
  stampIn,
} from './the-record-and-the-claim-of-a-pi-plugins-refresh.ts';
export {
  type PiPluginsRefresh,
  bringTheBuiltFilesOfThePiPluginsUpToDate,
} from './bringing-the-built-files-of-the-pi-plugins-up-to-date.ts';
export {
  type BuildAnswer,
  buildOne,
  refreshWithTheClaimHeld,
  waitForAnotherStartsRefresh,
} from './building-every-pi-plugin-that-owes-a-build.ts';
