/**
 The daily update's merge guard, restore side: putting conflicting paths back to the branch's own content, and listing
 the owned files that differ from the branch's head.

 @module
 */

import type { FileText, } from './daily-update-file-absence.ts';
import {
  repositoryPathsOfSnapshot,
  uniquePaths,
  writeReconciledPath,
} from './daily-update-merge-guard.ts';
import { absoluteOf, } from './daily-update-restore-files.ts';
import type { DailyUpdateEffects, } from './daily-update-run-types.ts';

/**
 Puts the listed paths to the branch's own content without consulting the update's work, for a conflict that refused the
 group.

 @param effects - the outside world

 @param paths - repository-relative paths to put back

 @example
 ```ts
 await restorePathsToHead({ effects, paths: conflictPaths, },);
 ```
 */
export async function restorePathsToHead({
  effects,
  paths,
}: {
  readonly effects: DailyUpdateEffects;
  readonly paths: readonly string[];
},): Promise<void> {
  /**
   The branch head as it is now.
   */
  const head = await effects.headCommit();
  /**
   The effects' Git read.
   */
  const { textAtCommit, } = effects;
  if (textAtCommit === undefined)
    throw new Error('the effects cannot read a file at a commit, which the merge guard needs');
  await Promise.all(
    uniquePaths(paths,)
      .map(async function restore(repositoryPath,) {
        /**
         Text the branch carries at the path, or absence.
         */
        const desired = await textAtCommit({
          commit: head,
          path: repositoryPath,
        },);
        await writeReconciledPath({
          effects,
          absolutePath: absoluteOf({
            repository: effects.repository,
            repositoryPath,
          },),
          text: desired,
        },);
      },),
  );
}

/**
 Lists the tracked files a group owns whose text differs from the branch's current head.

 @param effects - the outside world

 @param snapshot - the text each file had when the group began

 @returns repository-relative paths that differ from the branch head

 @example
 ```ts
 await changedOwnedPathsAgainstHead({ effects, snapshot, },);
 ```
 */
export async function changedOwnedPathsAgainstHead({
  effects,
  snapshot,
}: {
  readonly effects: DailyUpdateEffects;
  readonly snapshot: ReadonlyMap<string, FileText>;
},): Promise<readonly string[]> {
  /**
   The branch head as it is now.
   */
  const head = await effects.headCommit();
  /**
   The effects' Git read.
   */
  const { textAtCommit, } = effects;
  if (textAtCommit === undefined)
    throw new Error('the effects cannot read a file at a commit, which the merge guard needs');
  /**
   Paths whose checkout text differs from the head's text, each pair side by side.
   */
  const changed = await Promise.all(
    repositoryPathsOfSnapshot({
      snapshot,
      repository: effects.repository,
    },)
      .map(async function differs(repositoryPath,) {
        /**
         Absolute path of the file.
         */
        const absolutePath = absoluteOf({
          repository: effects.repository,
          repositoryPath,
        },);
        /**
         Text the file holds now.
         */
        const current = await effects.readText(absolutePath,);
        /**
         Text the branch head carries at the path.
         */
        const headText = await textAtCommit({
          commit: head,
          path: repositoryPath,
        },);
        return current === headText ? [] : [repositoryPath,];
      },),
  );
  return changed.flat();
}
