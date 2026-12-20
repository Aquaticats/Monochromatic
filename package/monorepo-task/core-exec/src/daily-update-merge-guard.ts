/**
 The daily update's lock-free guard against writing over a merge that landed while it ran.

 The update reads the checkout and later writes some of it back. A merge that lands on the branch meanwhile moves `HEAD`
 and changes files the update read earlier. Before each write the update reads the branch's head and the file again and
 hands the two changed versions to a three-way merge, so an entry the merge added stays in the result. A conflict is
 refused rather than either version written over the other.

 @module
 */

import {
  FILE_NOT_THERE,
  type FileText,
} from './daily-update-file-absence.ts';
import { mergedTextOf, } from './daily-update-merge-text.ts';
import type { UpdateGroup, } from './daily-update-plan.ts';
import {
  absoluteOf,
  relativeOf,
  snapshotFilesOf,
  snapshotGroup,
} from './daily-update-restore-files.ts';
import type { DailyUpdateEffects, } from './daily-update-run-types.ts';

/**
 How many times one guard pass re-reads the branch before giving up on a branch that keeps moving.
 Measured against the wrapper's own eight side-ref attempts (`SIDE_REF_ATTEMPTS`); more landings in one merge pass than
 this is refused rather than chased without a bound.
 */
export const MAXIMUM_MERGE_GUARD_ROUNDS = 8;

/**
 The error a guard pass throws when a merge that landed and the update changed the same text.
 */
export class MergeConflictError extends Error {
  /**
   Repository-relative paths whose two changed versions conflict.
   */
  readonly paths: readonly string[];

  /**
   Builds the refusal, naming every conflicting path.

   @param paths - repository-relative paths whose two changed versions conflict

   @example
   ```ts
   throw new MergeConflictError(['rust-catalog.toml',]);
   ```
   */
  constructor(paths: readonly string[],) {
    super(
      `a merge that landed during the run conflicts with the update in: ${paths.join(', ',)}. Nothing of the group was `
        + 'written over the merge; run the update again on the merged branch.',
    );
    this.name = 'MergeConflictError';
    this.paths = paths;
  }
}

/**
 The repository-relative paths of the tracked files a group's snapshot holds.

 @param snapshot - absolute path to the text or absence each file had when the group began

 @param repository - absolute repository path

 @returns repository-relative paths, in snapshot order

 @example
 ```ts
 repositoryPathsOfSnapshot({ snapshot, repository: '/r', });
 ```
 */
export function repositoryPathsOfSnapshot({
  snapshot,
  repository,
}: {
  readonly snapshot: ReadonlyMap<string, FileText>;
  readonly repository: string;
},): readonly string[] {
  /**
   Paths inside the repository, in snapshot order.
   */
  const paths: string[] = [];
  for (const {
    absolutePath,
  } of snapshotFilesOf(snapshot,)) {
    /**
     Repository-relative path, empty for a file outside the repository.
     */
    const repositoryPath = relativeOf({
      repository,
      absolutePath,
    },);
    if (repositoryPath !== '')
      paths.push(repositoryPath,);
  }
  return paths;
}

/**
 Removes repeated paths while keeping their first occurrence.

 @param paths - repository-relative paths

 @returns the paths without repeats, in order

 @example
 ```ts
 uniquePaths(['a', 'b', 'a',]); // ['a', 'b']
 ```
 */
export function uniquePaths(paths: readonly string[],): readonly string[] {
  /**
   Paths seen so far.
   */
  const seen = new Set<string>();
  /**
   Paths kept so far.
   */
  const kept: string[] = [];
  for (const path of paths) {
    if (seen.has(path,))
      continue;
    seen.add(path,);
    kept.push(path,);
  }
  return kept;
}

/**
 One snapshot round, retrying on the next round when the head moved between its two reads.

 @param effects - the outside world

 @param group - the group to snapshot

 @param round - rounds already tried

 @returns the snapshot and the head it was taken at

 @throws Error when the branch keeps moving through every round

 @example
 ```ts
 await snapshotOnRound({ effects, group, round: 0, },);
 ```
 */
async function snapshotOnRound({
  effects,
  group,
  round,
}: {
  readonly effects: DailyUpdateEffects;
  readonly group: UpdateGroup;
  readonly round: number;
},): Promise<{
  readonly snapshot: ReadonlyMap<string, FileText>;
  readonly head: string;
}> {
  if (round >= MAXIMUM_MERGE_GUARD_ROUNDS) {
    throw new Error(
      `the branch moved through all ${String(MAXIMUM_MERGE_GUARD_ROUNDS,)} snapshot rounds, so the group did not start`,
    );
  }
  /**
   Head before the snapshot.
   */
  const before = await effects.headCommit();
  /**
   The group's files as they stand.
   */
  const snapshot = await snapshotGroup({
    effects,
    group,
  },);
  /**
   Head after the snapshot.
   */
  const after = await effects.headCommit();
  if (before === after)
    return {
      snapshot,
      head: after,
    };
  return await snapshotOnRound({
    effects,
    group,
    round: round + 1,
  },);
}

/**
 Reads the branch's head, takes a group's snapshot, and reads the head again; when a merge landed during the reads, it
 takes the snapshot again on the new head.

 @param effects - the outside world

 @param group - the group to snapshot

 @returns the snapshot and the head it was taken at

 @throws Error when the branch keeps moving through every round

 @example
 ```ts
 const { snapshot, head: baseHead, } = await snapshotAtOneHead({ effects, group, },);
 ```
 */
export async function snapshotAtOneHead({
  effects,
  group,
}: {
  readonly effects: DailyUpdateEffects;
  readonly group: UpdateGroup;
},): Promise<{
  readonly snapshot: ReadonlyMap<string, FileText>;
  readonly head: string;
}> {
  return await snapshotOnRound({
    effects,
    group,
    round: 0,
  },);
}

/**
 What one path's three versions become against the branch's head.
 */
type PathDecision =
  | {
    readonly kind: 'keep';
    readonly absolutePath: string;
    readonly text: FileText;
  }
    | {
      readonly kind: 'conflict';
      readonly repositoryPath: string;
    };

/**
 Decides one path against the merged head.

 @param effects - the outside world

 @param baseHead - the branch head the group's snapshot was taken at

 @param head - the branch head now

 @param repositoryPath - repository-relative path

 @returns the text to keep, or a conflict naming the path

 @example
 ```ts
 await decidePathAgainstHead({ effects, baseHead, head, repositoryPath: 'rust-catalog.toml', },);
 ```
 */
async function decidePathAgainstHead({
  effects,
  baseHead,
  head,
  repositoryPath,
}: {
  readonly effects: DailyUpdateEffects;
  readonly baseHead: string;
  readonly head: string;
  readonly repositoryPath: string;
},): Promise<PathDecision> {
  /**
   The effects' Git reads, absent when these effects cannot guard a merge.
   */
  const {
    textAtCommit,
    mergeTexts,
  } = effects;
  if (textAtCommit === undefined) {
    throw new Error('the effects cannot read a file at a commit, which the merge guard needs');
  }
  if (mergeTexts === undefined) {
    throw new Error('the effects cannot merge two changed texts, which the merge guard needs');
  }
  /**
   Text of the path when the group began, on the group's base commit.
   */
  const base = await textAtCommit({
    commit: baseHead,
    path: repositoryPath,
  },);
  /**
   Text of the path on the branch after the merge.
   */
  const headText = await textAtCommit({
    commit: head,
    path: repositoryPath,
  },);
  /**
   Absolute path of the file in the checkout.
   */
  const absolutePath = absoluteOf({
    repository: effects.repository,
    repositoryPath,
  },);
  /**
   Text the update left in the checkout.
   */
  const work = await effects.readText(absolutePath,);
  /**
   What the three versions become.
   */
  const merged = await mergedTextOf({
    base,
    head: headText,
    work,
    mergeTexts,
  },);
  if (merged.kind === 'conflict')
    return {
      kind: 'conflict',
      repositoryPath,
    };
  return {
    kind: 'keep',
    absolutePath,
    text: merged.text,
  };
}

/**
 Writes one reconciled path into the checkout, leaving it alone when its text already matches.

 @param effects - the outside world

 @param absolutePath - absolute path of the file

 @param text - the text the path should hold, or absence

 @example
 ```ts
 await writeReconciledPath({ effects, absolutePath: '/r/a', text: 'merged', },);
 ```
 */
export async function writeReconciledPath({
  effects,
  absolutePath,
  text,
}: {
  readonly effects: DailyUpdateEffects;
  readonly absolutePath: string;
  readonly text: FileText;
},): Promise<void> {
  /**
   What the file holds now.
   */
  const current = await effects.readText(absolutePath,);
  if (current === text)
    return;
  if (text === FILE_NOT_THERE) {
    await effects.removeFile(absolutePath,);
    return;
  }
  await effects.writeText({
    absolutePath,
    text,
  },);
}

/**
 One reconciliation round against the current head.

 @param effects - the outside world

 @param baseHead - the branch head the group's snapshot was taken at

 @param wanted - repository-relative paths to reconcile

 @param round - rounds already tried

 @returns the branch head the reconciled checkout now stands on

 @throws MergeConflictError when both sides changed the same text

 @throws Error when the branch keeps moving through every round

 @example
 ```ts
 await reconcileRound({ effects, baseHead, wanted: ['a',], round: 0, },);
 ```
 */
async function reconcileRound({
  effects,
  baseHead,
  wanted,
  round,
}: {
  readonly effects: DailyUpdateEffects;
  readonly baseHead: string;
  readonly wanted: readonly string[];
  readonly round: number;
},): Promise<string> {
  if (round >= MAXIMUM_MERGE_GUARD_ROUNDS) {
    throw new Error(
      `the branch moved through all ${String(MAXIMUM_MERGE_GUARD_ROUNDS,)} merge-guard rounds, so nothing more was written`,
    );
  }
  /**
   The branch head as it is now.
   */
  const head = await effects.headCommit();
  if ((head === baseHead) || (wanted.length === 0))
    return head;
  /**
   Every path's decision, all read side by side.
   */
  const decisions = await Promise.all(wanted.map(async function decide(repositoryPath,) {
    return await decidePathAgainstHead({
      effects,
      baseHead,
      head,
      repositoryPath,
    },);
  },),);
  /**
   Paths whose two changed versions conflict.
   */
  const conflicts = decisions
    .filter(function isConflict(decision,) {
      return decision.kind === 'conflict';
    },)
    .map(function repositoryPathOf(decision,) {
      return decision.kind === 'conflict' ? decision.repositoryPath : '';
    },);
  if (conflicts.length > 0)
    throw new MergeConflictError(conflicts,);
  // A merge that landed while these texts were merged is reconciled on the next round from the same base.
  /**
   The head read again before anything is written.
   */
  const beforeWriting = await effects.headCommit();
  if (beforeWriting !== head) {
    return await reconcileRound({
      effects,
      baseHead,
      wanted,
      round: round + 1,
    },);
  }
  await Promise.all(decisions.map(async function write(decision,) {
    if (decision.kind === 'keep') {
      await writeReconciledPath({
        effects,
        absolutePath: decision.absolutePath,
        text: decision.text,
      },);
    }
  },),);
  /**
   The head read again after the writes.
   */
  const afterWriting = await effects.headCommit();
  if (afterWriting === head)
    return head;
  return await reconcileRound({
    effects,
    baseHead,
    wanted,
    round: round + 1,
  },);
}

/**
 Reconciles the listed paths with a merge that landed since the group began.

 A side that did not change keeps the other side's text; when both changed, Git's three-way merge makes one text and a
 conflict throws {@link MergeConflictError} before any conflicting path is written.

 @param effects - the outside world

 @param baseHead - the branch head the group's snapshot was taken at

 @param paths - repository-relative paths to reconcile

 @returns the branch head the reconciled checkout now stands on

 @throws MergeConflictError when both sides changed the same text

 @throws Error when the branch keeps moving through every round

 @example
 ```ts
 await reconcilePathsWithHead({ effects, baseHead, paths: ['rust-catalog.toml',], },);
 ```
 */
export async function reconcilePathsWithHead({
  effects,
  baseHead,
  paths,
}: {
  readonly effects: DailyUpdateEffects;
  readonly baseHead: string;
  readonly paths: readonly string[];
},): Promise<string> {
  return await reconcileRound({
    effects,
    baseHead,
    wanted: uniquePaths(paths,),
    round: 0,
  },);
}
