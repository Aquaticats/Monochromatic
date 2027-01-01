/**
 Resolving, downloading and checking the run whose built plugin bundles the command takes.

 Every refusal prints one line and returns a refusal to the caller, so the caller writes no file when any check fails.

 @module
 */

import {
  mkdir,
  mkdtemp,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  committedPluginBundlesOf,
  type CommittedPluginBundle,
} from './ci-push-checks-plugin-bundles-discovery.ts';
import { pathsOfNullSeparatedListing, } from './ci-push-checks-plugin-bundles-git.ts';
import {
  type Absence,
  NOTHING_FOUND,
  present,
} from './ci-push-checks-types.ts';
import {
  bundleFilePathWithinFolders,
  PLUGIN_BUNDLES_ARTIFACT_NAME,
} from './plugin-bundles-built-artifact.ts';
import type { NamedRun, } from './take-plugin-bundles-command-line.ts';
import {
  newestFailedRunOf,
} from './take-plugin-bundles-failed-run.ts';
import {
  EVENTS_ONLY_WRITERS_START,
  gitAnswerOf,
  PUSH_CHECKS_WORKFLOW,
  runMetadataOf,
  type TakePluginBundlesProgramRunner,
} from './take-plugin-bundles-programs.ts';

//region Constants

/**
 Prefix of the temporary download folder inside the agent scratch folder.
 */
const TEMP_FOLDER_PREFIX = 'take-plugin-bundles-';

//endregion Constants

//region Types

/**
 The run resolved for this invocation: its number and head commit.
 */
export type ResolvedRun = {
  /**
   The run's number.
   */
  readonly runIdentifier: string;
  /**
   The commit the run tested.
   */
  readonly headSha: string;
};

/**
 The temporary folder a downloaded artifact was extracted into.
 */
export type DownloadedArtifact = {
  /**
   The extract folder.
   */
  readonly folder: string;
  /**
   Removes the folder when the `await using` scope ends.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

//endregion Types


//region Resolving and downloading one run

/**
 Resolves which run to take, from its number or from the checked out branch's newest failed run.

 @param cwd - checkout root

 @param run - program runner

 @param named - the command line's run selection

 @param printError - prints a refusal line

 @returns the resolved run, or nothing when a refusal was printed

 @example
 ```ts
 await resolvedRunOf({ cwd, run, named, printError });
 ```
 */
export async function resolvedRunOf({
  cwd,
  run,
  named,
  printError,
}: {
  readonly cwd: string;
  readonly run: TakePluginBundlesProgramRunner;
  readonly named: NamedRun;
  readonly printError: (line: string,) => void;
},): Promise<Absence<ResolvedRun>> {
  if (named.kind === 'refused') return NOTHING_FOUND;
  if (named.kind === 'named') {
    /**
     What GitHub answered for the named run.
     */
    const metadata = await runMetadataOf({
      run,
      cwd,
      runIdentifier: named.runIdentifier,
    },);
    if (!metadata.present) {
      printError(`::error::take-plugin-bundles: gh run view could not read run ${named.runIdentifier}.`,);
      return NOTHING_FOUND;
    }
    /**
     The event that started the named run.
     */
    const { event, } = metadata.value;
    if (!EVENTS_ONLY_WRITERS_START.includes(event,)) {
      printError(
        `::error::take-plugin-bundles: run ${named.runIdentifier} was started by "${event}", and only runs started by `
          + `${EVENTS_ONLY_WRITERS_START.join(', ',)} are taken: anybody can open a pull request, and these files run here.`,
      );
      return NOTHING_FOUND;
    }
    return metadata;
  }
  /**
   What `git branch --show-current` answered.
   */
  const branchAnswer = await gitAnswerOf({
    cwd,
    run,
    args: [
      'branch',
      '--show-current',
    ],
  },);
  if (!branchAnswer.present) {
    printError('::error::take-plugin-bundles: git branch --show-current failed, so the checked out branch is unknown.',);
    return NOTHING_FOUND;
  }
  /**
   The branch command's standard output.
   */
  const branchAnswerValue = branchAnswer.value;
  /**
   The branch command's standard output.
   */
  const branchText = branchAnswerValue.stdout;
  /**
   The checked out branch name, empty for a detached checkout.
   */
  const branch = branchText.trim();
  if (branch === '') {
    printError('::error::take-plugin-bundles: no branch is checked out; give the run number to take.',);
    return NOTHING_FOUND;
  }
  /**
   The newest failed run of this branch.
   */
  const lookup = await newestFailedRunOf({
    run,
    cwd,
    branch,
  },);
  if (!lookup.found) {
    if (lookup.reason !== '') {
      printError(`::error::take-plugin-bundles: ${lookup.reason}; give the run number to take.`,);
      return NOTHING_FOUND;
    }
    printError(
      `::error::take-plugin-bundles: no failed ${PUSH_CHECKS_WORKFLOW} run was found on branch ${branch}; give the run number to take.`,
    );
    return NOTHING_FOUND;
  }
  return present({
    runIdentifier: lookup.runIdentifier,
    headSha: lookup.headSha,
  },);
}

/**
 Downloads one run's artifact into a temporary folder under the agent scratch folder.

 The scratch folder follows rule `ATH`: `gh`'s AppArmor profile on this machine refuses to open a destination folder
 inside the checkout, and allows the account's `temp/agent` folder.

 @param cwd - checkout root

 @param temporaryRoot - folder that receives the temporary download folder

 @param run - program runner

 @param runIdentifier - the run's number

 @param printError - prints a refusal line

 @returns the extracted folder, or nothing when GitHub had no artifact to give

 @example
 ```ts
 await downloadArtifactOf({ cwd, temporaryRoot, run, runIdentifier: '123', printError });
 ```
 */
export async function downloadArtifactOf({
  cwd,
  temporaryRoot,
  run,
  runIdentifier,
  printError,
}: {
  readonly cwd: string;
  readonly temporaryRoot: string;
  readonly run: TakePluginBundlesProgramRunner;
  readonly runIdentifier: string;
  readonly printError: (line: string,) => void;
},): Promise<Absence<DownloadedArtifact>> {
  await mkdir(
    temporaryRoot,
    {
      recursive: true,
      mode: 0o700,
    },
  );
  /**
   The temporary folder `gh run download` extracts the artifact into.
   */
  const downloadFolder = await mkdtemp(join(
    temporaryRoot,
    TEMP_FOLDER_PREFIX,
  ),);
  /**
   What `gh run download` answered.
   */
  const downloaded = await run({
    file: 'gh',
    args: [
      'run',
      'download',
      runIdentifier,
      '--name',
      PLUGIN_BUNDLES_ARTIFACT_NAME,
      '--dir',
      downloadFolder,
    ],
    cwd,
  },);
  if (downloaded.status !== 0) {
    /**
     GitHub's own last words, when it wrote any.
     */
    const stderrText = downloaded.stderr;
    /**
     GitHub's own last words, trimmed.
     */
    const reason = stderrText.trim();
    /**
     The reason after the status, with a colon when GitHub wrote one.
     */
    const detail = reason === '' ? '' : `: ${reason}`;
    printError(
      `::error::take-plugin-bundles: run ${runIdentifier} has no ${PLUGIN_BUNDLES_ARTIFACT_NAME} artifact to take `
        + `(gh run download ended with status ${String(downloaded.status,)}${detail}).`,
    );
    await rm(
      downloadFolder,
      {
        force: true,
        recursive: true,
      },
    );
    return NOTHING_FOUND;
  }
  return present({
    folder: downloadFolder,
    [Symbol.asyncDispose]: async function dispose(): Promise<void> {
      await rm(
        downloadFolder,
        {
          force: true,
          recursive: true,
        },
      );
    },
  },);
}

//endregion Resolving and downloading one run

//region Validating artifact paths

/**
 Validates every artifact path against the checkout's committed bundle folders.

 @param cwd - checkout root

 @param run - program runner

 @param files - artifact files, from its root

 @param printError - prints a refusal line

 @returns whether every file may be written

 @example
 ```ts
 await bundleFoldersAccept({ cwd, run, files, printError });
 ```
 */
export async function bundleFoldersAccept({
  cwd,
  run,
  files,
  printError,
}: {
  readonly cwd: string;
  readonly run: TakePluginBundlesProgramRunner;
  readonly files: readonly string[];
  readonly printError: (line: string,) => void;
},): Promise<boolean> {
  /**
   What `git ls-files` answered in the checkout.
   */
  const listing = await gitAnswerOf({
    cwd,
    run,
    args: [
      'ls-files',
      '-z',
    ],
  },);
  if (!listing.present) {
    printError('::error::take-plugin-bundles: git ls-files failed, so the committed bundle folders are unknown.',);
    return false;
  }
  /**
   The listing command's answer.
   */
  const listingValue = listing.value;
  /**
   Every committed bundle the tracked listing names.
   */
  const bundles = committedPluginBundlesOf({
    trackedPaths: pathsOfNullSeparatedListing({ text: listingValue.stdout, },),
  },);
  /**
   Every committed bundle folder in the checkout.
   */
  const bundleFolders = bundles.map(function folderOf(
    bundle: CommittedPluginBundle,
  ): string {
    return bundle.folder;
  },);
  for (const path of files) {
    /**
     Whether the path stays inside one committed bundle folder.
     */
    const inside = bundleFilePathWithinFolders({
      bundleFolders,
      path,
    },);
    if (!inside.present) {
      printError(
        `::error::take-plugin-bundles: artifact path ${path} is outside the committed plugin bundle folders; nothing was written.`,
      );
      return false;
    }
  }
  return true;
}

//endregion Validating artifact paths
