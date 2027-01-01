/**
 The lines a pass prints about a worktree at a run's name that no run folder claims: the first sighting and the instant its bound
 runs out, the worktree it removed and why, the folder a process works in that keeps it, a record it could not read, and a record
 it forgot.

 @module
 */

import { UNCLAIMED_WORKTREE_BOUND_MILLISECONDS, } from './driver-constants.ts';
import type {
  SightingOutcome,
  SightingToDrop,
} from './a-worktree-no-run-folder-claims.ts';

//region The lines

/**
 Reads an instant as the text a person reads.

 @param milliseconds - the instant, in milliseconds since the epoch

 @returns the instant as `Date` writes it

 @example
 ```ts
 const shown = instantOf(1_700_000_000_000,);
 ```
 */
function instantOf(milliseconds: number,): string {
  return new Date(milliseconds,)
    .toISOString();
}

/**
 Reads the line a pass prints about what it decided for one worktree at a run's name.

 @param runName - the run name the worktree is named for

 @param decision - what the pass decided, or what git answered when it removed the worktree

 @returns the line, which names the run name first

 @example
 ```ts
 const line = lineOfSightingDecision({ runName: 'a-run', decision: { action: 'remove', firstSeenAtMilliseconds: 1_700_000_000_000, }, },);
 ```
 */
export function lineOfSightingDecision({
  runName,
  decision,
}: {
  readonly runName: string;
  readonly decision: SightingOutcome;
},): string {
  /**
   The instant the first sighting's bound runs out, from the instant the bound the owner set is counted from.
   */
  const due = ('firstSeenAtMilliseconds' in decision)
    ? instantOf(decision.firstSeenAtMilliseconds + UNCLAIMED_WORKTREE_BOUND_MILLISECONDS,)
    : '';
  /**
   When the first sighting was, in the words a line says it with.
   */
  const since = ('firstSeenAtMilliseconds' in decision)
    ? `since ${instantOf(decision.firstSeenAtMilliseconds,)}, when a pass first saw it`
    : '';
  if (decision.action === 'first-sighting') {
    return `${runName}: no run folder of that name claims the worktree, so a pass saw it first at `
      + `${instantOf(decision.firstSeenAtMilliseconds,)}; it is removed at ${due}`
      + ' unless a run folder of that name claims it';
  }
  if (decision.action === 'keep-before-bound') {
    return `${runName}: left alone, no run folder of that name claims the worktree and a pass first saw it at `
      + `${instantOf(decision.firstSeenAtMilliseconds,)}, so it is removed at ${due}`
      + ' unless a run folder of that name claims it';
  }
  if (decision.action === 'keep-while-in-use') {
    return `${runName}: left alone, no run folder of that name claims the worktree and a process still works in `
      + `${decision.folder}, so it waits for the next pass`;
  }
  if (decision.action === 'keep-unreadable-record') {
    return `${runName}: left alone, the record of when a pass first saw the worktree cannot be read `
      + `(${decision.problem}), so it is kept`;
  }
  if (decision.action === 'remove') {
    return `${runName}: would remove the worktree, because no run folder of that name has claimed it ${since}`;
  }
  if (decision.status === 0) {
    return `${runName}: removed the worktree, because no run folder of that name has claimed it ${since}`;
  }
  return `${runName}: left alone, because no run folder of that name has claimed the worktree ${since}, `
    + `and git could not remove it (status ${String(decision.status,)}: ${decision.complaint})`;
}

/**
 Reads the line a pass prints about a record it dropped.

 @param dropped - the record, and why the pass dropped it

 @returns the line, which names the run name first

 @example
 ```ts
 const line = lineOfDroppedSighting({ dropped: { runName: 'a-run', because: 'gone', }, },);
 ```
 */
export function lineOfDroppedSighting({
  dropped,
}: {
  readonly dropped: SightingToDrop;
},): string {
  /**
   What became of the worktree, in the words the line says it with.
   */
  const because = (dropped.because === 'claimed')
    ? 'a run folder of that name claims it now'
    : 'its worktree is gone';
  return `${dropped.runName}: dropped the record of when a pass first saw its worktree, because ${because}`;
}

//endregion The lines a pass prints
//endregion The lines
