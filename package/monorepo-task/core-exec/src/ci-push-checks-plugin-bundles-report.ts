/**
 The lines the plugin-bundle check prints when a build fails or its bytes disagree with the commit.

 A red line names the plugin, the file, and the one command that rebuilds and repairs it.

 @module
 */

import {
  type CommittedPluginBundle,
  pluginNameOf,
} from './ci-push-checks-plugin-bundles-discovery.ts';
import type { GitStatusEntry, } from './ci-push-checks-plugin-bundles-git.ts';
import { PLUGIN_BUNDLES_TAKE_COMMAND, } from './plugin-bundles-built-artifact.ts';

//region The status words

/**
 The status code Git gives an untracked path in `git status --porcelain=v1`.
 */
const UNTRACKED_STATUS = '??';

/**
 The letter Git gives a deleted path in `git status --porcelain=v1`.
 */
const DELETED_STATUS_LETTER = 'D';

//endregion The status words

//region The lines

/**
 The error line for one file whose bytes the build and the commit disagree about.

 @param bundle - the plugin bundle the file belongs to

 @param entry - the file's Git status

 @param command - the one command that repairs the bundle

 @returns one `::error::` line

 @example
 ```ts
 formatDriftLine({ bundle, entry, command });
 ```
 */
export function formatDriftLine({
  bundle,
  entry,
  command,
}: {
  readonly bundle: CommittedPluginBundle;
  readonly entry: GitStatusEntry;
  readonly command: string;
},): string {
  /**
   The words that say how the file disagrees with the commit.
   */
  const difference = entry.status === UNTRACKED_STATUS
    ? `the build writes ${entry.path}, which the commit does not hold`
    : entry.status
      .includes(DELETED_STATUS_LETTER,)
      ? `the commit holds ${entry.path}, which the build no longer writes`
      : `${entry.path} differs from what its source builds`;
  return `::error::plugin ${pluginNameOf({ plugin: bundle.plugin, },)} (${bundle.plugin}): ${difference}; `
    + `run \`${command}\` and commit the result, or write what GitHub built with \`${PLUGIN_BUNDLES_TAKE_COMMAND}\`.`;
}

/**
 The error line for a plugin whose build task failed, so none of its files could be compared.

 @param bundle - the plugin bundle whose build failed

 @param status - the build task's exit status

 @param command - the one command that rebuilds the bundle

 @returns one `::error::` line

 @example
 ```ts
 formatBuildFailureLine({ bundle, status: 1, command });
 ```
 */
export function formatBuildFailureLine({
  bundle,
  status,
  command,
}: {
  readonly bundle: CommittedPluginBundle;
  readonly status: number;
  readonly command: string;
},): string {
  return `::error::plugin ${pluginNameOf({ plugin: bundle.plugin, },)} (${bundle.plugin}): its build failed with exit `
    + `status ${String(status,)}; run \`${command}\` to reproduce it and fix the build.`;
}

/**
 The error line for a plugin whose changed-file listing Git refused.

 @param bundle - the plugin bundle whose listing failed

 @param status - the Git exit status

 @param command - the one command that rebuilds the bundle

 @returns one `::error::` line

 @example
 ```ts
 formatStatusFailureLine({ bundle, status: 1, command });
 ```
 */
export function formatStatusFailureLine({
  bundle,
  status,
  command,
}: {
  readonly bundle: CommittedPluginBundle;
  readonly status: number;
  readonly command: string;
},): string {
  return `::error::plugin ${pluginNameOf({ plugin: bundle.plugin, },)} (${bundle.plugin}): reading what its build changed `
    + `failed with exit status ${String(status,)}; run \`${command}\` after the checkout is readable again.`;
}

//endregion The lines
