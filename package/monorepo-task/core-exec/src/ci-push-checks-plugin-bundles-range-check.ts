/**
 Deciding from the push's range whether the plugin-bundle check has any build to run.

 A range that changes no plugin source or workspace dependency and no root build input ends the check without building.
 A range Git cannot diff refuses the check rather than treating the failure as "no change".

 @module
 */

import type { CommittedPluginBundle, } from './ci-push-checks-plugin-bundles-discovery.ts';
import { pathsOfNullSeparatedListing, } from './ci-push-checks-plugin-bundles-git.ts';
import type { PluginBundleProgramRunner, } from './ci-push-checks-plugin-bundles-program.ts';
import {
  buildsAffectedByChangedPaths,
  trackedManifestsOf,
} from './ci-push-checks-plugin-bundles-range.ts';
import type { ManifestFile, } from './ci-push-checks-manifests.ts';

//region The decision

/**
 What the range says about running builds: run them, agree without them, or refuse the check.
 */
export type RangeDecision = 'build' | 'agree' | 'refused';

/**
 Every workspace manifest the tracked listing names, with its text.

 @param trackedPaths - every path Git tracks in the checkout

 @param readText - reads one tracked path's text

 @returns each manifest with its text, in the listing's order

 @example
 ```ts
 await manifestsFromCheckout({ trackedPaths, readText });
 ```
 */
async function manifestsFromCheckout({
  trackedPaths,
  readText,
}: {
  readonly trackedPaths: readonly string[];
  readonly readText: (path: string,) => Promise<string>;
},): Promise<readonly ManifestFile[]> {
  return await Promise.all(
    trackedManifestsOf({ trackedPaths, },)
      .map(async function manifest(path: string,): Promise<ManifestFile> {
        return {
          path,
          text: await readText(path,),
        };
      },),
  );
}

/**
 What one range says about whether any committed build needs running.

 @param since - the plan's range start for this check

 @param cwd - the checkout root

 @param trackedPaths - every path Git tracks in the checkout

 @param bundles - every committed build in this checkout

 @param readText - reads a tracked manifest's text, relative to the checkout root

 @param runGit - runs Git's diff command

 @param print - prints an agreement line

 @param printError - prints a refusal line

 @returns `build` when the range changes what a build reads, `agree` when it changes nothing a build reads, and `refused`
   when Git refuses the diff

 @example
 ```ts
 const decision = await rangeBuildDecision({ since, cwd, trackedPaths, bundles, readText, runGit, print, printError });
 ```
 */
export async function rangeBuildDecision({
  since,
  cwd,
  trackedPaths,
  bundles,
  readText,
  runGit,
  print,
  printError,
}: {
  readonly since: string;
  readonly cwd: string;
  readonly trackedPaths: readonly string[];
  readonly bundles: readonly CommittedPluginBundle[];
  readonly readText: (path: string,) => Promise<string>;
  readonly runGit: PluginBundleProgramRunner;
  readonly print: (line: string,) => void;
  readonly printError: (line: string,) => void;
},): Promise<RangeDecision> {
  /**
   What `git diff` answered for the check's range.
   */
  const diff = await runGit({
    file: 'git',
    args: [
      'diff',
      '--name-only',
      '--no-renames',
      '-z',
      since,
      'HEAD',
    ],
    cwd,
  },);
  if (diff.status !== 0) {
    printError(
      `::error::git diff since ${since} ended with status ${String(diff.status,)}; the committed plugin bundles `
        + 'cannot be judged without knowing which paths changed.',
    );
    return 'refused';
  }
  /**
   The paths the check's range changed.
   */
  const changedPaths = pathsOfNullSeparatedListing({ text: diff.stdout, },);
  if (changedPaths.length === 0) {
    print(
      `No path changed since ${since}; ${String(bundles.length,)} committed plugin bundle folder(s) need no build.`,
    );
    return 'agree';
  }
  if (!buildsAffectedByChangedPaths({
    bundles,
    changedPaths,
    manifests: await manifestsFromCheckout({
      trackedPaths,
      readText,
    },),
  },)) {
    print(
      `The range since ${since} changes nothing any committed plugin build reads; `
        + `${String(bundles.length,)} bundle folder(s) need no build.`,
    );
    return 'agree';
  }
  return 'build';
}

//endregion The decision
