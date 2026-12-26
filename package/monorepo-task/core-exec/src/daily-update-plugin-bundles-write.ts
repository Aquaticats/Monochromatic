/**
 Writing the plugin bundle files a red GitHub run built into the checkout and committing them with explicit paths.

 The artifact is downloaded through `gh run download` into the update's scratch folder, read with the take command's own
 artifact readers, filtered so no plugin whose own files or a lock file changed since the update's commit is overwritten,
 checked against the checkout's committed bundle folders, and committed as one update commit.

 @module
 */

import {
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  artifactFilesOf,
  artifactRootOf,
} from './plugin-bundles-artifact-files.ts';
import {
  bundleFilePathWithinFolders,
  PLUGIN_BUNDLES_ARTIFACT_NAME,
} from './plugin-bundles-built-artifact.ts';
import {
  builtFolderOfPath,
  committedPluginBundlesOf,
} from './ci-push-checks-plugin-bundles-discovery.ts';
import { isPluginBundleLockFile, } from './daily-update-check-git.ts';
import {
  FILE_NOT_THERE,
  type FileText,
} from './daily-update-file-absence.ts';
import type {
  CheckEffects,
} from './daily-update-package-check-types.ts';
import type { DailyUpdateEffects, } from './daily-update-run-types.ts';
import { downloadArtifactOf, type DownloadedArtifact, } from './take-plugin-bundles-run.ts';
import type { TakePluginBundlesProgramRunner, } from './take-plugin-bundles-programs.ts';

//region Types

/**
 One artifact file and the committed build folder it belongs to.
 */
type BundleChoice = {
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
   */
  async function runGh(request: Parameters<TakePluginBundlesProgramRunner>[0],): ReturnType<TakePluginBundlesProgramRunner> {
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
    const artifactRoot = await artifactRootOf({ downloadFolder: downloaded.value.folder, },);
    /**
     Artifact files and refused paths.
     */
    const artifact = await artifactFilesOf({ root: artifactRoot, },);
    if (artifact.refused.length > 0) {
      throw new Error(
        `artifact path ${artifact.refused[0] ?? ''} is not a regular file; nothing was written.`,
      );
    }
    if (artifact.files.length === 0) {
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
function choicesOf(files: readonly string[],): readonly BundleChoice[] {
  return files.map(function choiceOf(path: string,): BundleChoice {
    /**
     The committed build folder holding the path, if any.
     */
    const built = builtFolderOfPath({ path, },);
    if (!built.present)
      throw new Error(`artifact path ${path} is outside the committed plugin bundle folders; nothing was written.`,);
    return {
      path,
      plugin: built.value.plugin,
      folder: built.value.folder,
    };
  },);
}

/**
 Splits the choices into those that may be written and those whose plugin moved since the update's commit.

 @param choices - artifact files with their plugins

 @param changedPaths - paths changed since the update's commit

 @param commit - the update's commit

 @returns the kept choices and the problem lines for skipped plugins

 @example
 ```ts
 splitChoicesByNewerState({ choices, changedPaths: [], commit: 'abc', },);
 ```
 */
function splitChoicesByNewerState({
  choices,
  changedPaths,
  commit,
}: {
  readonly choices: readonly BundleChoice[];
  readonly changedPaths: readonly string[];
  readonly commit: string;
},): {
  readonly kept: readonly BundleChoice[];
  readonly problems: readonly string[];
} {
  /**
   The lock files that moved since the update's commit.
   */
  const lockChanges = changedPaths.filter(isPluginBundleLockFile,);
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
     Why this plugin is left alone, empty when it may be written.
     */
    const reason = ownChanges.length > 0
      ? `its own files changed since the update's commit ${commit}: ${
        ownChanges.slice(0, 5,)
          .join(', ',)
      }${ownChanges.length > 5 ? ` and ${String(ownChanges.length - 5,)} more` : ''}`
      : lockChanges.length > 0
      ? `a lock file changed since the update's commit ${commit}: ${
        lockChanges.slice(0, 5,)
          .join(', ',)
      }${lockChanges.length > 5 ? ` and ${String(lockChanges.length - 5,)} more` : ''}`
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
async function requireBundleFolders({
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
    if (!bundleFilePathWithinFolders({ bundleFolders: folders, path, },).present)
      throw new Error(`artifact path ${path} is outside the committed plugin bundle folders; nothing was written.`,);
  }
}

//endregion Choosing what may be written

//region Writing and committing

/**
 Takes the bundle files a red run built and commits them at their explicit paths.

 @param effects - the outside world

 @param checkEffects - the outside world of the report

 @param problems - where the owner's lines are collected

 @param runId - the red run's number

 @param commit - the update's commit whose bundles the run built

 @returns the commit made, or an empty string when every plugin was left alone

 @throws Error when download, reading, validation or the commit fails

 @example
 ```ts
 await takePluginBundlesArtifact({ effects, checkEffects, problems: [], runId: '123', commit: 'abc', },);
 ```
 */
export async function takePluginBundlesArtifact({
  effects,
  checkEffects,
  problems,
  runId,
  commit,
}: {
  readonly effects: DailyUpdateEffects;
  readonly checkEffects: CheckEffects;
  readonly problems: string[];
  readonly runId: string;
  readonly commit: string;
},): Promise<{ readonly commit: string }> {
  /**
   What the artifact download left.
   */
  const downloaded = await downloadPluginBundles({
    checkEffects,
    repository: effects.repository,
    runId,
  },);
  /**
   Removes the downloaded artifact folder when the take ends.
   */
  await using downloadCleanup = downloaded.download;
  /**
   Artifact files with their plugin folders.
   */
  const choices = choicesOf(downloaded.files,);
  /**
   Where the branch stood before any write.
   */
  const headBefore = await effects.headCommit();
  /**
   Whether a problem line was already told.
   */
  function tell(line: string,): void {
    if (!problems.includes(line,)) {
      problems.push(line,);
      effects.log(line,);
    }
  }
  /**
   What may be written now.
   */
  const first = splitChoicesByNewerState({
    choices,
    changedPaths: headBefore === commit
      ? []
      : await checkEffects.changedPathsBetween({ from: commit, to: headBefore, },),
    commit,
  },);
  for (const line of first.problems) tell(line,);
  if (first.kept.length === 0) {
    effects.log('plugin bundles: no bundle file was written; every plugin is at a newer state than the update commit.',);
    return { commit: '', };
  }
  await requireBundleFolders({
    effects,
    paths: first.kept.map(function pathOf(choice,) {
      return choice.path;
    },),
  },);
  /**
   Each destination's text before this step wrote it, for a branch that moves during the writes.
   */
  const originals = new Map<string, FileText>();
  await Promise.all(first.kept.map(async function remember(choice,) {
    originals.set(
      choice.path,
      await effects.readText(join(effects.repository, choice.path,),),
    );
  },),);
  await Promise.all(first.kept.map(async function writeOne(choice,) {
    /**
     The built text of this bundle file.
     */
    const text = await readFile(join(downloaded.artifactRoot, choice.path,), 'utf8',);
    await effects.writeText({
      absolutePath: join(effects.repository, choice.path,),
      text,
    },);
  },),);
  /**
   Whether every path stays after a last look at the branch.
   */
  async function settleMovedBranch(): Promise<readonly BundleChoice[]> {
    /**
     Where the branch stood before the commit.
     */
    const headBeforeCommit = await effects.headCommit();
    if (headBeforeCommit === headBefore) return first.kept;
    /**
     What may still be written after the branch moved.
     */
    const again = splitChoicesByNewerState({
      choices: first.kept,
      changedPaths: await checkEffects.changedPathsBetween({ from: commit, to: headBeforeCommit, },),
      commit,
    },);
    for (const line of again.problems) tell(line,);
    /**
     Whether this path stays.
     */
    const stays = new Set(again.kept.map(function pathOf(choice,) {
      return choice.path;
    },),);
    for (const choice of first.kept) {
      if (stays.has(choice.path,)) continue;
      /**
       Absolute path of the file to restore.
       */
      const absolutePath = join(effects.repository, choice.path,);
      /**
       The file's text before this step wrote it.
       */
      const original = originals.get(choice.path,);
      if (original === FILE_NOT_THERE) await effects.removeFile(absolutePath,);
      else if (original !== undefined) await effects.writeText({ absolutePath, text: original, },);
    }
    return again.kept;
  }
  /**
   What stays after a last look at the branch.
   */
  const finalChoices = await settleMovedBranch();
  if (finalChoices.length === 0) {
    effects.log('plugin bundles: no bundle file was written; every plugin is at a newer state than the update commit.',);
    return { commit: '', };
  }
  /**
   Paths the bundle commit holds.
   */
  const paths = finalChoices.map(function pathOf(choice,) {
    return choice.path;
  },);
  /**
   The bundle commit message.
   */
  const message = `chore(*): daily update of the plugin bundle files GitHub built\n\nRun ${runId} of commit ${commit} built them. Changed files: ${String(paths.length,)}.`;
  try {
    await effects.commit({ message, paths, },);
  }
  catch (error) {
    throw new Error(`the plugin bundle files could not be committed: ${String(error,)}`, { cause: error, },);
  }
  for (const path of paths) effects.log(`plugin bundles: committed ${path}`,);
  return { commit: await effects.headCommit(), };
}

//endregion Writing and committing
