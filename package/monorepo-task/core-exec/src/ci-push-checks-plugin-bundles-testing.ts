/**
 Built testing seam for the check of the committed plugin bundles.

 This sub-entry exists only so package tests exercise bundled code. Every re-exported declaration is internal and carries
 no compatibility promise: the workflow runs the check from source, and nothing imports this seam but the tests beside it.

 @module
 */

export {
  checkCommittedPluginBundles,
  type PluginBundleCheckOptions,
  type PluginBundleCheckOptionsWithRange,
  type PluginBundleProgramAnswer,
  type PluginBundleProgramRequest,
  type PluginBundleProgramRunner,
} from './ci-push-checks-plugin-bundles.ts';
export {
  committedPluginBundlesOf,
  pluginBuildCommandOf,
  pluginBuildTaskOf,
  pluginNameOf,
  type CommittedPluginBundle,
} from './ci-push-checks-plugin-bundles-discovery.ts';
export {
  pathsOfNullSeparatedListing,
  statusEntriesOf,
  type GitStatusEntry,
} from './ci-push-checks-plugin-bundles-git.ts';
export {
  BUILD_ROOT_INPUTS,
  buildsAffectedByChangedPaths,
  trackedManifestsOf,
} from './ci-push-checks-plugin-bundles-range.ts';
export {
  artifactFilesOf,
  artifactRootOf,
  builtFilesToKeep,
  bundleFilePathWithinFolder,
  bundleFilePathWithinFolders,
  clearPluginBundleArtifact,
  keepBuiltBundleFiles,
  PLUGIN_BUNDLES_ARTIFACT_FOLDER,
  PLUGIN_BUNDLES_ARTIFACT_NAME,
  PLUGIN_BUNDLES_TAKE_COMMAND,
  PLUGIN_BUNDLES_TAKE_TARGET,
} from './plugin-bundles-built-artifact.ts';
export {
  takePluginBundles,
  type TakePluginBundlesOptions,
  type TakePluginBundlesProgramAnswer,
  type TakePluginBundlesProgramRequest,
  type TakePluginBundlesProgramRunner,
} from './take-plugin-bundles-logic.ts';
export {
  isRunIdentifier,
  newestFailedRunOf,
  runMetadataOf,
} from './take-plugin-bundles-programs.ts';
