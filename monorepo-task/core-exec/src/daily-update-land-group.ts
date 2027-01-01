/**
 One group's landing: runs its steps with the merge guard around every command, reconciles the checkout with a merge that
 landed during the run, commits what changed and restores on failure.

 @module
 */

import type { FileText, } from './daily-update-file-absence.ts';
import {
  MergeConflictError,
  reconcilePathsWithHead,
  repositoryPathsOfSnapshot,
  uniquePaths,
} from './daily-update-merge-guard.ts';
import {
  changedOwnedPathsAgainstHead,
  restorePathsToHead,
} from './daily-update-merge-restore.ts';
import {
  selects,
  type UpdateGroup,
} from './daily-update-plan.ts';
import {
  changedOwnedPaths,
  restoreFiles,
} from './daily-update-restore-files.ts';
import { runSteps, } from './daily-update-run-steps.ts';
import type {
  DailyUpdateEffects,
  GroupReport,
} from './daily-update-run-types.ts';

/**
 Reconciles the group's paths with a merge that landed, restoring the merged branch's text on a conflict and recording
 the problem.

 @param effects - the outside world

 @param group - the group

 @param snapshot - the state each of the group's files had before it began

 @param baseHead - the branch head the snapshot was taken at

 @param paths - repository-relative paths to reconcile

 @param when - words for when the merge was met, for the problem line

 @param problems - where the problem line is added

 @returns whether the group failed and the head the checkout stands on

 @example
 ```ts
 const reconciled = await carryMerge({ effects, group, snapshot, baseHead, paths, when: 'before the commit', problems, },);
 ```
 */
async function carryMerge({
  effects,
  group,
  snapshot,
  baseHead,
  paths,
  when,
  problems,
}: {
  readonly effects: DailyUpdateEffects;
  readonly group: UpdateGroup;
  readonly snapshot: ReadonlyMap<string, FileText>;
  readonly baseHead: string;
  readonly paths: readonly string[];
  readonly when: string;
  readonly problems: string[];
},): Promise<{
  /**
   Whether the group must fail because both sides changed the same text.
   */
  readonly failed: boolean;
  /**
   The branch head the checkout now stands on.
   */
  readonly head: string;
}> {
  try {
    /**
     The head the reconciled checkout stands on.
     */
    const head = await reconcilePathsWithHead({
      effects,
      baseHead,
      paths,
    },);
    return {
      failed: false,
      head,
    };
  }
  catch (error) {
    if (error instanceof MergeConflictError) {
      await restoreFiles({
        effects,
        snapshot,
        baseHead,
      },);
      await restorePathsToHead({
        effects,
        paths: error.paths,
      },);
    }
    problems.push(`${group.name}: a merge landed ${when}: ${String(error,)}`,);
    return {
      failed: true,
      head: baseHead,
    };
  }
}

/**
 Says a group is unchanged for the report.

 @param group - the group

 @param problems - the problems to report

 @param heldTools - the tools the group held apart

 @param failedSteps - the steps that failed on a command

 @returns the unchanged report

 @example
 ```ts
 unchangedReport({ group, problems: [], heldTools: [], failedSteps: [], },);
 ```
 */
function unchangedReport({
  group,
  problems,
  heldTools,
  failedSteps,
}: {
  readonly group: UpdateGroup;
  readonly problems: readonly string[];
  readonly heldTools: GroupReport['heldTools'];
  readonly failedSteps: GroupReport['failedSteps'];
},): GroupReport {
  return {
    name: group.name,
    outcome: 'unchanged',
    committed: [],
    commit: '',
    problems,
    heldTools,
    failedSteps,
  };
}

/**
 Runs a group's steps and commits what they changed.

 @param effects - the outside world

 @param group - the group

 @param snapshot - the state each of the group's files had before it began

 @param baseHead - the branch head the snapshot was taken at

 @param dirtyBefore - repository-relative paths of the files that were already dirty

 @returns what happened, including every problem the owner should read

 @example
 ```ts
 const report = await landGroup({ effects, group, snapshot, baseHead, dirtyBefore, },);
 ```
 */
export async function landGroup({
  effects,
  group,
  snapshot,
  baseHead,
  dirtyBefore,
}: {
  readonly effects: DailyUpdateEffects;
  readonly group: UpdateGroup;
  readonly snapshot: ReadonlyMap<string, FileText>;
  readonly baseHead: string;
  readonly dirtyBefore: readonly string[];
},): Promise<GroupReport> {
  /**
   Paths the group's snapshot holds inside the repository.
   */
  const snapshotPaths = repositoryPathsOfSnapshot({
    snapshot,
    repository: effects.repository,
  },);
  /**
   Effects whose commands reconcile the group's files with a merge that landed while the command ran.
   */
  const guardedEffects: DailyUpdateEffects = {
    ...effects,
    runCommand: async function runGuarded(command,) {
      /**
       What the command answered.
       */
      const outcome = await effects.runCommand(command,);
      await reconcilePathsWithHead({
        effects,
        baseHead,
        paths: snapshotPaths,
      },);
      return outcome;
    },
  };
  /**
   Problems found by the steps, and whether a hard step ended the group.
   */
  const stepResult = await runSteps({
    effects: guardedEffects,
    group,
    snapshot,
    baseHead,
  },);
  /**
   Problems so far, to which later findings are added.
   */
  const problems: string[] = [...stepResult.problems,];
  if (stepResult.ended) {
    try {
      /**
       Files a step wrote outside the group's ownership, which the restore does not cover.
       */
      const dirtyAfterEnd = (await effects.dirtyPaths()).filter(function isNew(repositoryPath,) {
        return !dirtyBefore.includes(repositoryPath,);
      },);
      await reconcilePathsWithHead({
        effects,
        baseHead,
        paths: dirtyAfterEnd,
      },);
    }
    catch (error) {
      if (error instanceof MergeConflictError) {
        await restorePathsToHead({
          effects,
          paths: error.paths,
        },);
      }
      problems.push(`${group.name}: a merge landed while the group failed: ${String(error,)}`,);
    }
    return {
      name: group.name,
      outcome: 'failed',
      committed: [],
      commit: '',
      problems,
      heldTools: stepResult.heldTools,
      failedSteps: stepResult.failedSteps,
    };
  }

  /**
   Files changed outside the group's ownership, which the update does not commit.
   */
  const dirtyBeforeCommit = await effects.dirtyPaths();
  /**
   Paths to reconcile with a merge that landed during the run: the group's own files and any file a step wrote.
   */
  const reconcilePaths = uniquePaths([
    ...snapshotPaths,
    ...dirtyBeforeCommit.filter(function isNew(repositoryPath,) {
      return !dirtyBefore.includes(repositoryPath,);
    },),
  ],);
  /**
   The reconciliation after the steps.
   */
  const afterSteps = await carryMerge({
    effects,
    group,
    snapshot,
    baseHead,
    paths: reconcilePaths,
    when: 'while the group ran',
    problems,
  },);
  if (afterSteps.failed) {
    return {
      name: group.name,
      outcome: 'failed',
      committed: [],
      commit: '',
      problems,
      heldTools: stepResult.heldTools,
      failedSteps: stepResult.failedSteps,
    };
  }
  /**
   Owned files whose text changed during the run, against the branch head now.
   */
  const changedBeforeCommit = (afterSteps.head === baseHead)
    ? await changedOwnedPaths({
      effects,
      snapshot,
    },)
    : await changedOwnedPathsAgainstHead({
      effects,
      snapshot,
    },);

  /**
   Files changed outside the group's ownership, which the update does not commit.
   */
  const dirtyAfter = await effects.dirtyPaths();
  /**
   Files that changed during the run but are not part of the group.
   */
  const unexpected = dirtyAfter.filter(function isNewAndForeign(repositoryPath,) {
    return (!dirtyBefore.includes(repositoryPath,)) && (!selects({
      selector: group.owns,
      repositoryPath,
    },));
  },);
  if (unexpected.length > 0) {
    problems.push(
      `${group.name}: these files changed but are not part of the group, so they were left uncommitted: ${
        unexpected.join(', ',)
      }`,
    );
  }

  if ((changedBeforeCommit.length === 0) || (group.commitSubject === '')) {
    return unchangedReport({
      group,
      problems,
      heldTools: stepResult.heldTools,
      failedSteps: stepResult.failedSteps,
    },);
  }

  // A merge that landed since the last read is reconciled once more before the commit names its paths.
  /**
   The reconciliation just before the commit.
   */
  const beforeCommit = await carryMerge({
    effects,
    group,
    snapshot,
    baseHead,
    paths: reconcilePaths,
    when: 'before the commit',
    problems,
  },);
  if (beforeCommit.failed) {
    return {
      name: group.name,
      outcome: 'failed',
      committed: [],
      commit: '',
      problems,
      heldTools: stepResult.heldTools,
      failedSteps: stepResult.failedSteps,
    };
  }
  /**
   Owned files committed now, against the branch head the commit lands on.
   */
  const changed = (beforeCommit.head === baseHead)
    ? changedBeforeCommit
    : await changedOwnedPathsAgainstHead({
      effects,
      snapshot,
    },);
  if ((changed.length === 0) || (group.commitSubject === '')) {
    return unchangedReport({
      group,
      problems,
      heldTools: stepResult.heldTools,
      failedSteps: stepResult.failedSteps,
    },);
  }

  /**
   Commit message: the subject, then what moved and what went wrong.
   */
  const message = [
    group.commitSubject,
    '',
    `Changed files: ${changed.length}.`,
    ...problems,
  ].join('\n',);
  try {
    await effects.commit({
      message,
      paths: changed,
    },);
  }
  catch (error) {
    problems.push(
      `${group.name}: the commit failed (${String(error,)}); the changed files stay in the working tree: ${
        changed.join(', ',)
      }`,
    );
    return {
      name: group.name,
      outcome: 'failed',
      committed: [],
      commit: '',
      problems,
      heldTools: stepResult.heldTools,
      failedSteps: stepResult.failedSteps,
    };
  }
  return {
    name: group.name,
    outcome: 'landed',
    committed: changed,
    commit: await effects.headCommit(),
    problems,
    heldTools: stepResult.heldTools,
    failedSteps: stepResult.failedSteps,
  };
}
