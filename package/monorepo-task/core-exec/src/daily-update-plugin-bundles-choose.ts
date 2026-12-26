/**
 Downloading one red `plugin-bundles` run's artifact for the daily update, reading its files and choosing which may be
 written without overwriting a plugin that moved since the update's commit.

 @module
 */

import {
  builtFolderOfPath,
  committedPluginBundlesOf,
} from './ci-push-checks-plugin-bundles-discovery.ts';
import { isPluginBundleLockFile, } from './daily-update-check-git.ts';
import type { CheckEffects, } from './daily-update-package-check-types.ts';
import type { DailyUpdateEffects, } from './daily-update-run-types.ts';
import {
  artifactFilesOf,
  artifactRootOf,
} from './plugin-bundles-artifact-files.ts';
import {
  bundleFilePathWithinFolders,
  PLUGIN_BUNDLES_ARTIFACT_NAME,
} from './plugin-bundles-built-artifact.ts';
import {
  downloadArtifactOf,
  type DownloadedArtifact,
} from './take-plugin-bundles-run.ts';
import type { TakePluginBundlesProgramRunner, } from './take-plugin-bundles-programs.ts';

//region Constants

/**
 How many changed paths a problem line lists before counting the rest.
 */
const PATHS_IN_PROBLEM_LINE = 5;

//endregion Constants

//region Types

/**
 One artifact file and the committed build folder it belongs to.
 */
export type BundleChoice = {
  /**
   Repository-relative path of the file.
   */
  readonly path: string;
  /**
   Package folder of the plugin the file belongs to.
   */
  readonly plugin: string;
  /**
   The plugin's committed built folder.
   */
  readonly folder: string;
};

//endregion Types

//region Downloading and reading the artifact

/**
 Downloads one red run's artifact through the update's `gh` and reads its files.

 @param checkEffects - the outside world of the report

 @param repository - checkout root

 @param runId - the red run's number

 @returns the extracted folder and its artifact files

 @throws Error when the artifact is missing, holds no files, or holds a path that is not a regular file

 @example
 ```ts
 await downloadPluginBundles({ checkEffects, repository: '/r', runId: '123', },);
 ```
 */
export async function downloadPluginBundles({
  checkEffects,
  repository,
  runId,
}: {
  readonly checkEffects: CheckEffects;
  readonly repository: string;
  readonly runId: string;
},): Promise<{
  readonly download: DownloadedArtifact;
  readonly artifactRoot: string;
  readonly files: readonly string[];
}> {
  /**
   Refusal lines `gh` or the take command's downloader printed.
   */
  const refusals: string[] = [];
  /**
   Runs `gh` through the update's own check effects.

   @param request - the program runner's request

   @returns what `gh` printed and its status
   */
  async function runGh(
    request: Parameters<TakePluginBundlesProgramRunner>[0],
  ): ReturnType<TakePluginBundlesProgramRunner> {
    /**
     What `gh` answered.
     */
    const answer = await checkEffects.gh({
      args: [...request.args,],
      stdin: '',
    },);
    return {
      status: answer.exitCode,
      stdout: answer.stdout,
      stderr: answer.stderr,
    };
  }
  /**
   The artifact download, or that there was none.
   */
  const downloaded = await downloadArtifactOf({
    cwd: repository,
    temporaryRoot: checkEffects.temporaryRoot,
    run: runGh,
    runIdentifier: runId,
    printError(line,) {
      refusals.push(line,);
    },
  },);
  if (!downloaded.present) {
    throw new Error(
      refusals.join('\n',) || `run ${runId} has no ${PLUGIN_BUNDLES_ARTIFACT_NAME} artifact to take`,
    );
  }
  try {
    /**
     Extracted artifact root.
     */
    const artifactRoot = await artifactRootOf({ downloadFolder: downloaded.value
      .folder, },);
    /**
     Artifact files and refused paths.
     */
    const artifact = await artifactFilesOf({ root: artifactRoot, },);
    if (artifact.refused
      .length
      > 0) {
      throw new Error(
        `artifact path ${artifact.refused[0] ?? ''} is not a regular file; nothing was written.`,
      );
    }
    if (artifact.files
      .length
      === 0) {
      throw new Error(
        `run ${runId}'s ${PLUGIN_BUNDLES_ARTIFACT_NAME} artifact holds no files; nothing was written.`,
      );
    }
    return {
      download: downloaded.value,
      artifactRoot,
      files: artifact.files,
    };
  }
  catch (error) {
    await downloaded.value[Symbol.asyncDispose]();
    throw error;
  }
}

//endregion Downloading and reading the artifact

//region Choosing what may be written

/**
 Reads each artifact path's plugin folder, refusing a path outside a package's built folders.

 @param files - artifact files, from the artifact root

 @returns one choice per file

 @throws Error when a path sits outside every package's built folder

 @example
 ```ts
 choicesOf(['package/a/plugin/bundle/node/index.mjs',],);
 ```
 */
export function choicesOf(files: readonly string[],): readonly BundleChoice[] {
  return files.map(function choiceOf(path: string,): BundleChoice {
    /**
     The committed build folder holding the path, if any.
     */
    const built = builtFolderOfPath({ path, },);
    if (!built.present)
      throw new Error(`artifact path ${path} is outside the committed plugin bundle folders; nothing was written.`,);
    return {
      path,
      plugin: built.value
        .plugin,
      folder: built.value
        .folder,
    };
  },);
}

/**
 Lists the changed paths a problem line names, counting the rest beyond the cap.

 @param paths - changed paths

 @returns the named paths and a count of any beyond the cap

 @example
 ```ts
 namedPathsOf(['a', 'b',],);
 ```
 */
function namedPathsOf(paths: readonly string[],): string {
  /**
   The paths listed in the problem line.
   */
  const named = paths.slice(
    0,
    PATHS_IN_PROBLEM_LINE,
  )
    .join(', ',);
  /**
   How many changed paths are beyond the cap.
   */
  const rest = paths.length - PATHS_IN_PROBLEM_LINE;
  return rest > 0 ? `${named} and ${String(rest,)} more` : named;
}

/**
 Splits the choices into those that may be written and those whose plugin holds uncommitted work or moved since the
 update's commit.

 @param choices - artifact files with their plugins

 @param changedPaths - paths changed since the update's commit

 @param commit - the update's commit

 @param uncommittedPaths - paths with changes nobody committed yet, none when this step wrote files itself

 @returns the kept choices and the problem lines for skipped plugins

 @example
 ```ts
 splitChoicesByNewerState({ choices, changedPaths: [], commit: 'abc', },);
 ```
 */
export function splitChoicesByNewerState({
  choices,
  changedPaths,
  commit,
  uncommittedPaths = [],
}: {
  readonly choices: readonly BundleChoice[];
  readonly changedPaths: readonly string[];
  readonly commit: string;
  readonly uncommittedPaths?: readonly string[];
},): {
  readonly kept: readonly BundleChoice[];
  readonly problems: readonly string[];
} {
  /**
   The lock files that moved since the update's commit.
   */
  const lockChanges = changedPaths.filter(function isLockFile(path: string,): boolean {
    return isPluginBundleLockFile(path,);
  },);
  /**
   Skip reasons already printed for one plugin.
   */
  const skipped = new Set<string>();
  /**
   Problems for the plugins left as they are.
   */
  const problems: string[] = [];
  /**
   Choices that stay.
   */
  const kept: BundleChoice[] = [];
  for (const choice of choices) {
    /**
     Changed paths inside this choice's plugin folder.
     */
    const ownChanges = changedPaths.filter(function isOwnFile(path: string,): boolean {
      return path.startsWith(`${choice.plugin}/`,);
    },);
    /**
     Uncommitted paths inside this choice's plugin folder.
     */
    const ownWork = uncommittedPaths.filter(function isOwnFile(path: string,): boolean {
      return path.startsWith(`${choice.plugin}/`,);
    },);
    /**
     Why this plugin is left alone, empty when it may be written.
     */
    const reason = ownWork.length > 0
      ? `it holds uncommitted changes: ${namedPathsOf(ownWork,)}`
      : ownChanges.length > 0
        ? `its own files changed since the update's commit ${commit}: ${namedPathsOf(ownChanges,)}`
        : lockChanges.length > 0
          ? `a lock file changed since the update's commit ${commit}: ${namedPathsOf(lockChanges,)}`
          : '';
    if (reason !== '') {
      if (!skipped.has(choice.plugin,)) {
        skipped.add(choice.plugin,);
        problems.push(`Plugin bundles: left ${choice.plugin} as it was, because ${reason}`,);
      }
      continue;
    }
    kept.push(choice,);
  }
  return {
    kept,
    problems,
  };
}

/**
 Checks that every kept path stays inside a committed plugin bundle folder of the checkout.

 @param effects - the outside world

 @param paths - repository-relative paths to write

 @throws Error when one path leaves those folders

 @example
 ```ts
 await requireBundleFolders({ effects, paths: ['package/a/plugin/bundle/node/index.mjs',], },);
 ```
 */
export async function requireBundleFolders({
  effects,
  paths,
}: {
  readonly effects: DailyUpdateEffects;
  readonly paths: readonly string[];
},): Promise<void> {
  /**
   Every committed plugin bundle in the checkout.
   */
  const bundles = committedPluginBundlesOf({ trackedPaths: await effects.trackedPaths(), },);
  /**
   The committed bundle folders.
   */
  const folders = bundles.map(function folderOf(bundle,) {
    return bundle.folder;
  },);
  for (const path of paths) {
    if (!bundleFilePathWithinFolders({
      bundleFolders: folders,
      path,
    },)
      .present)
      throw new Error(`artifact path ${path} is outside the committed plugin bundle folders; nothing was written.`,);
  }
}

//endregion Choosing what may be written
