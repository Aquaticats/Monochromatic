/**
 The library surface of what a start owes the Pi plugins of this repository: the built file Pi loads of each, the record of the last
 refresh, and the build that brings them up to the commit main stands at. `index.ts` re-exports it.

 @module
 */

export {
  type BuiltFilesStamp,
  type PiPluginBuiltFile,
  BUILD_TASK_OF_A_PLUGIN,
  INSTALLED_LOCK_FILE_PARTS,
  LOCK_FILE_NAME,
  MANIFEST_FILE_NAME,
  PI_EXTENSIONS_FIELD,
  PLUGIN_SEARCH_ROOT_PARTS,
  PluginManifestUnreadableError,
  SOURCE_ENTRY_EXTENSION,
  WORKSPACE_FILE_NAME,
  builtFilesOfPluginFolder,
  lineOfAClaimThatCouldNotBeMade,
  lineOfACommitThatCouldNotBeRead,
  lineOfAFailedRebuild,
  lineOfARefreshAnotherStartIsDoing,
  lineOfARefreshThatStopped,
  lineOfAWorkingTreeThatCouldNotBeRead,
  lineOfAWorkingTreeWithChanges,
  lineOfAnInstallThatDoesNotMatchTheLock,
  lineOfAnUnreadableManifest,
  lineOfAnUnreadableRecord,
  linesOfTheFilesRebuilt,
  readsAsBuiltFilesStamp,
  stampIsCurrentFor,
  taskPathOfPlugin,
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
  type PluginPackagesOfACheckout,
  pluginPackagesOfACheckout,
} from './reading-the-plugin-packages-of-a-checkout.ts';
export {
  type BuildAnswer,
  buildOne,
  refreshWithTheClaimHeld,
  waitForAnotherStartsRefresh,
} from './building-every-pi-plugin-that-owes-a-build.ts';
export {
  type DeclaredSteps,
  BUNDLING_TARGET_NAME,
  PANTS_PROGRAM,
  runTheStepsDeclaredBeforeTheBundle,
  stepsDeclaredBeforeTheBundle,
} from './steps-a-plugin-declares-before-its-bundle.ts';
export {
  type AnswerOfACommand,
  complaintAndStatusOf,
  complaintOf,
} from './the-complaint-of-a-failed-command.ts';

/**
 The environment launcher's session `PATH` and program name, exported so a built-artifact test can reach them.
 */
export {
  LAUNCHER_PROGRAM,
  sessionPathOfAStart as environmentSessionPathOfAStart,
} from './the-session-path-of-a-start.ts';
