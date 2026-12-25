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
