/**
 Drops the records of first sightings that no longer belong to anything: a run folder claims the name now, or its worktree is gone.

 `a-worktree-no-run-folder-claims.ts` re-exports these at the path callers knew.

 @module
 */

import {
  dropSighting,
  sightingNamesIn,
} from './a-record-of-a-first-sighting.ts';
import {
  runNameOfWorktree,
  runWorktreesIn,
  worktreesIn,
} from './finished-worktrees.ts';
import {
  attemptsOfARun,
  entriesOrNothingIn,
} from './newest-finished-run-of-a-name.ts';
import { lineOfDroppedSighting, } from './the-lines-about-a-worktree-no-run-folder-claims.ts';

/**
 A record a pass drops, and which of the two reasons drops it.
 */
export type SightingToDrop = {
  /**
   The run name the record was written for.
   */
  readonly runName: string;

  /**
   Why the record goes: a run folder claims that name now, or its worktree is gone.
   */
  readonly because: 'claimed' | 'gone';
};

/**
 Reads the records a pass drops: the record of a name a run folder claims now, because the worktree is a run's own again, and the
 record of a name no worktree carries any more, because its worktree was removed while no pass was reading it.

 @param names - the run names the folder of records holds

 @param seenNames - the run names of every run worktree the pass read from git's listing

 @param claimedNames - the run names of the worktrees a run folder claims

 @returns the records to drop, in the order the folder listed them

 @example
 ```ts
 const dropped = sightingsToDrop({ names: ['a-run'], seenNames: ['a-run'], claimedNames: ['a-run'], },);
 ```
 */
export function sightingsToDrop({
  names,
  seenNames,
  claimedNames,
}: {
  readonly names: readonly string[];
  readonly seenNames: readonly string[];
  readonly claimedNames: readonly string[];
},): readonly SightingToDrop[] {
  /**
   The names a run folder claims, which no record belongs to any more.
   */
  const claimed = new Set(claimedNames,);
  /**
   The names a worktree of the listing still carries.
   */
  const seen = new Set(seenNames,);
  return names.flatMap(function reasonOf(runName,): readonly SightingToDrop[] {
    if (claimed.has(runName,)) {
      return [{
        runName,
        because: 'claimed',
      },];
    }
    if (!seen.has(runName,)) {
      return [{
        runName,
        because: 'gone',
      },];
    }
    return [];
  },);
}

//region The records a pass forgets

/**
 Drops the records of first sightings that no longer belong to anything, and answers the line to print about each: the record of
 a name a run folder claims now, and the record of a name whose worktree is gone.

 @param sightingsFolder - the folder the records of first sightings live in

 @param runsFolder - folder the driver writes one run folder per run into

 @param worktreesShown - what `git worktree list --porcelain` printed for the checkout

 @param worktreeFolder - the folder the launcher makes run worktrees under

 @returns the lines to print, one per record dropped

 @throws the error removing a record gave, other than a record that was already gone

 @example
 ```ts
 const lines = await dropStaleSightings({ sightingsFolder: '/repo/.claude/unclaimed-worktree-sightings', runsFolder: '/runs', worktreesShown: '', worktreeFolder: '/repo/.claude/worktrees', },);
 ```
 */
export async function dropStaleSightings({
  sightingsFolder,
  runsFolder,
  worktreesShown,
  worktreeFolder,
}: {
  readonly sightingsFolder: string;
  readonly runsFolder: string;
  readonly worktreesShown: string;
  readonly worktreeFolder: string;
},): Promise<readonly string[]> {
  /**
   The names of every run worktree the pass read, which is every name a record may still be kept for.
   */
  const seenNames = runWorktreesIn({
    worktrees: worktreesIn({ shown: worktreesShown, },),
    worktreeFolder,
  },)
    .map(function nameOf(worktree,) {
      return runNameOfWorktree({
        worktree,
        worktreeFolder,
      },);
    },);
  /**
   The names the folder of records holds.
   */
  const names = sightingNamesIn({ entries: await entriesOrNothingIn(sightingsFolder,), },);
  /**
   The names a run folder claims, which no record of a first sighting belongs to.
   */
  const claimedNames = await Promise.all(names.map(async function claimedWhenARunFolderNamesIt(runName,) {
    return ((await attemptsOfARun({
      runsFolder,
      runName,
    },)).length > 0)
      ? runName
      : '';
  },));
  /**
   The records this pass drops, and why each goes.
   */
  const dropped = sightingsToDrop({
    names,
    seenNames,
    claimedNames: claimedNames.filter(function isAName(name,) {
      return name !== '';
    },),
  },);
  await Promise.all(dropped.map(async function drop(record,) {
    await dropSighting({
      sightingsFolder,
      runName: record.runName,
    },);
  },));
  return dropped.map(function lineOf(record,) {
    return lineOfDroppedSighting({ dropped: record, },);
  },);
}

//endregion The records a pass forgets
