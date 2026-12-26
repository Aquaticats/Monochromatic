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
  type BundleChoice,
  choicesOf,
  downloadPluginBundles,
  requireBundleFolders,
  splitChoicesByNewerState,
} from './daily-update-plugin-bundles-choose.ts';
import {
  FILE_NOT_THERE,
  type FileText,
} from './daily-update-file-absence.ts';
import type { CheckEffects, } from './daily-update-package-check-types.ts';
import type { DailyUpdateEffects, } from './daily-update-run-types.ts';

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

   @param line - the problem line to tell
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
      : await checkEffects.changedPathsBetween({
        from: commit,
        to: headBefore,
      },),
    commit,
    uncommittedPaths: await effects.dirtyPaths(),
  },);
  for (const line of first.problems) tell(line,);
  if (first.kept
    .length
    === 0) {
    effects.log('plugin bundles: no bundle file was written; every plugin was left as it was.',);
    return { commit: '', };
  }
  await requireBundleFolders({
    effects,
    paths: first.kept
      .map(function pathOf(choice,) {
        return choice.path;
      },),
  },);
  /**
   Each destination's text before this step wrote it, for a branch that moves during the writes.
   */
  const originals = new Map<string, FileText>();
  await Promise.all(first.kept
    .map(async function remember(choice,) {
      originals.set(
        choice.path,
        await effects.readText(join(
          effects.repository,
          choice.path,
        ),),
      );
    },),);
  await Promise.all(first.kept
    .map(async function writeOne(choice,) {
      /**
       The built text of this bundle file.
       */
      const text = await readFile(
        join(
          downloaded.artifactRoot,
          choice.path,
        ),
        'utf8',
      );
      await effects.writeText({
        absolutePath: join(
          effects.repository,
          choice.path,
        ),
        text,
      },);
    },),);
  /**
   Restores a file this step wrote back to its text before the writes.

   @param choice - the artifact file to restore
   */
  async function restoreOne(choice: BundleChoice,): Promise<void> {
    /**
     The file's text before this step wrote it.
     */
    const original = originals.get(choice.path,);
    if (original === FILE_NOT_THERE) {
      await effects.removeFile(join(
        effects.repository,
        choice.path,
      ),);
      return;
    }
    if (original === undefined) return;
    await effects.writeText({
      absolutePath: join(
        effects.repository,
        choice.path,
      ),
      text: original,
    },);
  }
  /**
   Whether every path stays after a last look at the branch.

   @returns the choices that may be written

   @throws Error when the branch moved again and the changed paths cannot be read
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
      changedPaths: await checkEffects.changedPathsBetween({
        from: commit,
        to: headBeforeCommit,
      },),
      commit,
    },);
    for (const line of again.problems) tell(line,);
    /**
     Whether this path stays.
     */
    const stays = new Set(again.kept
      .map(function pathOf(choice,) {
        return choice.path;
      },),);
    await Promise.all(first.kept
      .filter(function movedPast(choice,) {
        return !stays.has(choice.path,);
      },)
      .map(restoreOne,),);
    return again.kept;
  }
  /**
   What stays after a last look at the branch.
   */
  const finalChoices = await settleMovedBranch();
  if (finalChoices.length === 0) {
    effects.log('plugin bundles: no bundle file was written; every plugin was left as it was.',);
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
    await effects.commit({
      message,
      paths,
    },);
  }
  catch (error) {
    // Files left written here would stand in the checkout as somebody's uncommitted change.
    await Promise.all(finalChoices.map(restoreOne,),);
    throw new Error(
      `the plugin bundle files could not be committed: ${String(error,)}`,
      { cause: error, },
    );
  }
  for (const path of paths) effects.log(`plugin bundles: committed ${path}`,);
  return { commit: await effects.headCommit(), };
}

//endregion Writing and committing
