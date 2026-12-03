/**
 The library surface of removing a run's worktree: which worktrees are finished and what may be done with one, the bound the owner
 set for a worktree at a run's name that no run folder claims, the record of when a pass first saw one, the decision a later pass
 reads from it, the records a pass forgets, the removal it asks git for, and the lines a pass prints. Kept in a file of its own so
 `index.ts` stays inside the line budget it is held to, the way the surfaces of starting and reviewing a run are.

 @module
 */

export {
  type Worktree,
  type WorktreeDecision,
  briefQueuedAfter,
  decideWorktree,
  folderSomeProcessWorksIn,
  ownFoldersOf,
  pausedNamesIn,
  readFileOrNothing,
  runNameOfWorktree,
  runWorktreesIn,
  worktreesIn,
  writtenAt,
} from './finished-worktrees.ts';
export { UNCLAIMED_WORKTREE_BOUND_MILLISECONDS, } from './driver-constants.ts';
export {
  type SightingRecord,
  dropSighting,
  readSighting,
  sightingNamesIn,
  sightingRecordPathOf,
  sightingsFolderOf,
  writeSighting,
} from './a-record-of-a-first-sighting.ts';
export {
  type SightingDecision,
  type SightingOfOneWorktree,
  type SightingOutcome,
  type SightingToDrop,
  decideSighting,
  decideUnclaimedSighting,
  dropStaleSightings,
  sightingOf,
  sightingsToDrop,
} from './a-worktree-no-run-folder-claims.ts';
export {
  lineOfDroppedSighting,
  lineOfSightingDecision,
} from './the-lines-about-a-worktree-no-run-folder-claims.ts';
