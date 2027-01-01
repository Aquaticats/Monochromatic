/**
 The check that builds every committed plugin bundle and compares the result with the file the commit holds.

 The subjects come from what Git tracks, not from a list, so a plugin added later is found the same way. Each package's
 own `build` task runs through Pants, then Git reports every tracked or untracked file under the built folder the build
 changed. A red check names the plugin, the file, and the one command that rebuilds and repairs
 it.

 @module
 */

import {
  committedPluginBundlesOf,
  type CommittedPluginBundle,
  pluginBuildCommandOf,
  pluginBuildTaskOf,
  pluginNameOf,
} from './ci-push-checks-plugin-bundles-discovery.ts';
import {
  pathsOfNullSeparatedListing,
  statusEntriesOf,
} from './ci-push-checks-plugin-bundles-git.ts';
import type {
  PluginBundleProgramRunner,
} from './ci-push-checks-plugin-bundles-program.ts';
import { rangeBuildDecision, } from './ci-push-checks-plugin-bundles-range-check.ts';
import {
  formatBuildFailureLine,
  formatDriftLine,
  formatStatusFailureLine,
} from './ci-push-checks-plugin-bundles-report.ts';
import {
  PANTS_PROGRAM,
  pantsExportCodegenArgsOf,
} from './pants-task-invocation.ts';
import { WHOLE_TREE_START, } from './ci-push-checks-types.ts';

export type {
  PluginBundleProgramAnswer,
  PluginBundleProgramRequest,
  PluginBundleProgramRunner,
} from './ci-push-checks-plugin-bundles-program.ts';

//region Constants

/**
 The status the check leaves when every committed build matches its source.
 */
const AGREEMENT_STATUS = 0;

/**
 The status the check leaves when a build failed or differs from its commit.
 */
const DISAGREEMENT_STATUS = 1;

//endregion Constants

//region Running the check

/**
 What the check prints, and the runners it reads Git and the task runner through.
 */
export type PluginBundleCheckOptions = {
  /**
   The checkout root every program runs in.
   */
  readonly cwd: string;
  /**
   Runs Git's listing and status commands.
   */
  readonly runGit: PluginBundleProgramRunner;
  /**
   Runs each plugin's own build task through Pants.
   */
  readonly runBuild: PluginBundleProgramRunner;
  /**
   Prints a line of the check's report.
   */
  readonly print: (line: string,) => void;
  /**
   Prints a line of the check's failures.
   */
  readonly printError: (line: string,) => void;
  /**
   Keeps the built files of one differing bundle, when the caller wants them for the run's artifact.
   */
  readonly keepBuilt?: (request: {
    readonly bundle: CommittedPluginBundle;
    readonly entries: readonly {
      readonly status: string;
      readonly path: string;
    }[];
  },) => Promise<void>;
};

/**
 What the check reads and runs, with the plan's range and the manifest reader it uses.
 */
export type PluginBundleCheckOptionsWithRange = PluginBundleCheckOptions & {
  /**
   The plan's range start for this check, or `whole-tree` when it examines every commit.
   */
  readonly since: string;
  /**
   Reads a tracked manifest's text, relative to the checkout root.
   */
  readonly readText: (path: string,) => Promise<string>;
};

/**
 Prints the lines one plugin's successful build changed, if any.

 @param bundle - the plugin bundle whose build ran

 @param entries - the tracked and untracked files the build changed

 @param command - the one command that rebuilds the bundle

 @param printError - prints a line of the check's failures

 @returns whether the bundle differed from its commit

 @example
 ```ts
 const differed = reportChangedFiles({ bundle, entries, command, printError });
 ```
 */
function reportChangedFiles({
  bundle,
  entries,
  command,
  printError,
}: {
  readonly bundle: CommittedPluginBundle;
  readonly entries: readonly {
    readonly status: string;
    readonly path: string;
  }[];
  readonly command: string;
  readonly printError: (line: string,) => void;
},): boolean {
  if (entries.length === 0) return false;
  for (const entry of entries) {
    printError(formatDriftLine({
      bundle,
      entry,
      command,
    },),);
  }
  return true;
}

/**
 Builds every committed plugin bundle and reports every file that does not match the commit.

 @param cwd - the checkout root every program runs in

 @param since - the plan's range start for this check, or `whole-tree` when it examines every commit

 @param readText - reads a tracked manifest's text, relative to the checkout root

 @param runGit - runs Git's listing, diff and status commands

 @param runBuild - runs each plugin's own build task through Pants

 @param print - prints a line of the check's report

 @param printError - prints a line of the check's failures

 @returns 0 when every discovered bundle matches its source, and 1 when one failed or differs, or none is tracked

 @example
 ```ts
 const status = await checkCommittedPluginBundles({ cwd, since, readText, runGit, runBuild, print, printError });
 ```
 */
export async function checkCommittedPluginBundles({
  cwd,
  since,
  readText,
  runGit,
  runBuild,
  print,
  printError,
  keepBuilt,
}: PluginBundleCheckOptionsWithRange,): Promise<number> {
  /**
   What `git ls-files` answered.
   */
  const listing = await runGit({
    file: 'git',
    args: [
      'ls-files',
      '-z',
    ],
    cwd,
  },);
  if (listing.status !== 0) {
    printError(
      `::error::git ls-files ended with status ${String(listing.status,)}; no committed plugin bundle can be found `
        + 'without the tracked file list.',
    );
    return DISAGREEMENT_STATUS;
  }
  /**
   Every path Git tracks in this checkout.
   */
  const trackedPaths = pathsOfNullSeparatedListing({ text: listing.stdout, },);
  /**
   Every package folder with committed build files.
   */
  const bundles = committedPluginBundlesOf({ trackedPaths, },);
  if (bundles.length === 0) {
    printError(
      '::error::No committed plugin bundle is tracked in this checkout: no tracked file sits under a package\'s '
        + 'bundle/node/ or dist/ folder, so the check would pass having built nothing. If the bundles moved, teach '
        + 'ci-push-checks-plugin-bundles-discovery.ts their folder. If the repository commits none any more, remove the '
        + 'plugin-bundles check from the catalogue and the workflow.',
    );
    return DISAGREEMENT_STATUS;
  }
  if (since !== WHOLE_TREE_START) {
    /**
     What the check's range says about running any build.
     */
    const decision = await rangeBuildDecision({
      since,
      cwd,
      trackedPaths,
      bundles,
      readText,
      runGit,
      print,
      printError,
    },);
    if (decision === 'refused') return DISAGREEMENT_STATUS;
    if (decision === 'agree') return AGREEMENT_STATUS;
  }
  print(`Checking ${String(bundles.length,)} committed plugin bundle folder(s) against their source.`,);
  /**
   The plugins whose build failed or whose files differ from the commit.
   */
  const failedBundles: string[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- each bundle builds in the one working tree, so two builds at once would race on the same files. */
  for (const bundle of bundles) {
    /**
     The one command that rebuilds this bundle.
     */
    const command = pluginBuildCommandOf({ plugin: bundle.plugin, },);
    /**
     What the plugin's own build task left.
     */
    const built = await runBuild({
      file: PANTS_PROGRAM,
      args: pantsExportCodegenArgsOf({ task: pluginBuildTaskOf({ plugin: bundle.plugin, },), },),
      cwd,
    },);
    if (built.status !== 0) {
      failedBundles.push(bundle.plugin,);
      for (const line of built.stdout
        .split('\n',)) {
        if (line !== '') printError(line,);
      }
      printError(formatBuildFailureLine({
        bundle,
        status: built.status,
        command,
      },),);
      continue;
    }
    /**
     What the build changed under the bundle's built folder.
     */
    const status = await runGit({
      file: 'git',
      args: [
        'status',
        '--porcelain=v1',
        '-z',
        '--untracked-files=all',
        '--no-renames',
        '--',
        bundle.folder,
      ],
      cwd,
    },);
    if (status.status !== 0) {
      failedBundles.push(bundle.plugin,);
      printError(formatStatusFailureLine({
        bundle,
        status: status.status,
        command,
      },),);
      continue;
    }
    /**
     The files the build changed under this bundle's built folder.
     */
    const entries = statusEntriesOf({ text: status.stdout, },);
    /**
     Whether the build changed any tracked or untracked file under the bundle's built folder.
     */
    const differed = reportChangedFiles({
      bundle,
      entries,
      command,
      printError,
    },);
    if (differed) {
      if (keepBuilt !== undefined) await keepBuilt({
        bundle,
        entries,
      },);
      failedBundles.push(bundle.plugin,);
      continue;
    }
    print(
      `plugin ${pluginNameOf({ plugin: bundle.plugin, },)} (${bundle.plugin}): `
        + `${String(bundle.files
          .length,)} committed file(s) match the build.`,
    );
  }
  /* oxlint-enable eslint/no-await-in-loop */
  if (failedBundles.length > 0) {
    printError(`${String(failedBundles.length,)} plugin bundle(s) are not what their source builds.`,);
    return DISAGREEMENT_STATUS;
  }
  return AGREEMENT_STATUS;
}

//endregion Running the check
