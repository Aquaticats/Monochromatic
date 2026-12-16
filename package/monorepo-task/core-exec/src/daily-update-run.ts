/**
 The daily update's runner: runs each group's steps, restores a failed group's files, commits what changed and tells the
 owner what failed.

 Every effect (commands, files, git, notifications) is passed in, so the sequencing rules are tested without a network.
 Rationale: `doc/planning/toolchain-always-latest.md` ("The daily update").

 @module
 */

import {
  FILE_NOT_THERE,
  type FileText,
} from './daily-update-file-absence.ts';
import { oneAfterAnother, } from './daily-update-one-after-another.ts';
import { runStep, } from './daily-update-run-one-step.ts';
import { runSteps, } from './daily-update-run-steps.ts';
import {
  selects,
  type UpdateGroup,
} from './daily-update-plan.ts';
import {
  absoluteOf,
  changedOwnedPaths,
  relativeOf,
  restoreFiles,
  snapshotGroup,
} from './daily-update-restore-files.ts';
import type {
  CommandOutcome,
  DailyUpdateEffects,
  GroupReport,
} from './daily-update-run-types.ts';

export type {
  CommandOutcome,
  CommandRun,
  DailyUpdateEffects,
  GroupReport,
  HeldTools,
} from './daily-update-run-types.ts';
export {
  absoluteOf,
  relativeOf,
  restoreFiles,
} from './daily-update-restore-files.ts';
export { runStep, } from './daily-update-run-one-step.ts';
export { runSteps, } from './daily-update-run-steps.ts';

/**
 Runs one group: checks that its files are clean, says so and does nothing on a machine that never had the group's
 toolchain, runs the steps, restores on a hard failure, commits what changed, and turns a throw into this group's
 failure alone.

 @param effects - the outside world

 @param group - the group

 @returns what happened, including every problem the owner should read

 @example
 ```ts
 const report = await runGroup({ effects, group, },);
 ```
 */
export async function runGroup({
  effects,
  group,
}: {
  readonly effects: DailyUpdateEffects;
  readonly group: UpdateGroup;
},): Promise<GroupReport> {
  /**
   Files with uncommitted changes that this group would change and commit.
   */
  const dirtyBefore = await effects.dirtyPaths();
  /**
   Owned files that were already dirty before the run.
   */
  const dirtyOwned = dirtyBefore.filter(function isOwned(repositoryPath,) {
    return selects({
      selector: group.owns,
      repositoryPath,
    },);
  },);
  if (dirtyOwned.length > 0) {
    return {
      name: group.name,
      outcome: 'skipped',
      committed: [],
      commit: '',
      problems: [
        `${group.name}: skipped because these files have uncommitted changes that the update would mix with its own: ${
          dirtyOwned.join(', ',)
        }. Commit or discard them and the next run picks the update up.`,
      ],
      heldTools: [],
    };
  }

  /**
   The file whose absence means this machine has nothing for the group to do, when the group names one.
   */
  const { absentMeansNothingToDo, } = group;
  if (absentMeansNothingToDo !== undefined) {
    /**
     What reading that file answered: its text, or `FILE_NOT_THERE` when nothing is at the path.
     */
    const present = await effects.readText(absentMeansNothingToDo.path,);
    if (present === FILE_NOT_THERE) {
      effects.log(absentMeansNothingToDo.line,);
      return {
        name: group.name,
        outcome: 'unchanged',
        committed: [],
        commit: '',
        problems: [],
        heldTools: [],
      };
    }
  }

  /**
   Tracked files the group may change, and the files outside the repository, with the state each has now.
   */
  const snapshot = await snapshotGroup({
    effects,
    group,
  },);
  try {
    return await landGroup({
      effects,
      group,
      snapshot,
      dirtyBefore,
    },);
  }
  catch (error) {
    return await groupThrew({
      effects,
      group,
      snapshot,
      error,
    },);
  }
}

/**
 Runs a group's steps and commits what they changed.

 @param effects - the outside world

 @param group - the group

 @param snapshot - the state each of the group's files had before it began

 @param dirtyBefore - repository-relative paths of the files that were already dirty

 @returns what happened, including every problem the owner should read

 @example
 ```ts
 const report = await landGroup({ effects, group, snapshot, dirtyBefore, },);
 ```
 */
async function landGroup({
  effects,
  group,
  snapshot,
  dirtyBefore,
}: {
  readonly effects: DailyUpdateEffects;
  readonly group: UpdateGroup;
  readonly snapshot: ReadonlyMap<string, FileText>;
  readonly dirtyBefore: readonly string[];
},): Promise<GroupReport> {
  /**
  /**
   Problems found by the steps, and whether a hard step ended the group.
   */
  const stepResult = await runSteps({
    effects,
    group,
    snapshot,
  },);
  /**
   Problems so far, to which later findings are added.
   */
  const problems: string[] = [...stepResult.problems,];
  if (stepResult.ended) {
    return {
      name: group.name,
      outcome: 'failed',
      committed: [],
      commit: '',
      problems,
      heldTools: stepResult.heldTools,
    };
  }

  /**
   Owned files whose text changed during the run.
   */
  const changed = await changedOwnedPaths({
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

  if ((changed.length === 0) || (group.commitSubject === '')) {
    return {
      name: group.name,
      outcome: 'unchanged',
      committed: [],
      commit: '',
      problems,
      heldTools: stepResult.heldTools,
    };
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
    };
  }
  return {
    name: group.name,
    outcome: 'landed',
    committed: changed,
    commit: await effects.headCommit(),
    problems,
    heldTools: stepResult.heldTools,
  };
}

/**
 Turns a throw from a group's steps into that group's failure: nothing is landed, and the group's files go back to the
 state they had before it began.

 @param effects - the outside world

 @param group - the group

 @param snapshot - the state each of the group's files had before it began

 @param error - what was thrown

 @returns the failure report, naming the group and what was thrown

 @example
 ```ts
 const report = await groupThrew({ effects, group, snapshot, error, },);
 ```
 */
async function groupThrew({
  effects,
  group,
  snapshot,
  error,
}: {
  readonly effects: DailyUpdateEffects;
  readonly group: UpdateGroup;
  readonly snapshot: ReadonlyMap<string, FileText>;
  readonly error: unknown;
},): Promise<GroupReport> {
  /**
   What the owner is told: the throw, and a second line when putting the files back failed too.
   */
  const problems: string[] = [
    `${group.name}: the group threw, so nothing from it was landed and its files were put back: ${String(error,)}`,
  ];
  try {
    await restoreFiles({
      effects,
      snapshot,
    },);
  }
  catch (restoreError) {
    problems.push(
      `${group.name}: putting its files back failed too, so they are as the group left them: ${String(restoreError,)}`,
    );
  }
  return {
    name: group.name,
    outcome: 'failed',
    committed: [],
    commit: '',
    problems,
    heldTools: [],
  };
}

/**
 Runs one group, turning a throw from before its steps ran into that group's failure so the later groups still run.

 @param effects - the outside world

 @param group - the group

 @returns the group's report, or the failure a throw became

 @example
 ```ts
 const report = await runGroupOrFailure({ effects, group, },);
 ```
 */
async function runGroupOrFailure({
  effects,
  group,
}: {
  readonly effects: DailyUpdateEffects;
  readonly group: UpdateGroup;
},): Promise<GroupReport> {
  try {
    return await runGroup({
      effects,
      group,
    },);
  }
  catch (error) {
    // A throw before the group read any file left nothing to put back, and the groups after it still run.
    return {
      name: group.name,
      outcome: 'failed',
      committed: [],
      commit: '',
      problems: [
        `${group.name}: the group threw before it changed anything, so nothing from it was landed: ${String(error,)}`,
      ],
      heldTools: [],
    };
  }
}

/**
 Runs every group in order and tells nobody: the caller decides how the reports reach the owner.
 A failed or skipped group never stops the groups after it.

 @param effects - the outside world

 @param groups - groups in the order they run

 @returns one report per group

 @example
 ```ts
 const reports = await runGroups({ effects, groups: dailyUpdateGroups({ globalLockPath, },), },);
 ```
 */
export async function runGroups({
  effects,
  groups,
}: {
  readonly effects: DailyUpdateEffects;
  readonly groups: readonly UpdateGroup[];
},): Promise<readonly GroupReport[]> {
  // Groups share the working tree and the toolchain, so they run one after another.
  /**
   One report per group, in order.
   */
  const reports = await Array.fromAsync(oneAfterAnother({
    items: groups,
    run: async function runLogged(group,): Promise<GroupReport> {
      effects.log(`group: ${group.name}`,);
      /**
       What the group did, or the failure a throw before its steps ran became.
       */
      const report = await runGroupOrFailure({
        effects,
        group,
      },);
      effects.log(`group ${group.name}: ${report.outcome} (${report.committed
        .length} files committed)`,);
      return report;
    },
  },),);

  return reports;
}

/**
 Every problem of every group, in group order.

 @param reports - what the groups did

 @returns the problems, empty when nothing went wrong

 @example
 ```ts
 const problems = groupProblems(reports,);
 ```
 */
export function groupProblems(reports: readonly GroupReport[],): readonly string[] {
  return reports.flatMap(function problemsOf(report,) {
    return report.problems;
  },);
}

/**
 Runs every group in order and tells the owner about anything that went wrong, in one notification.
 A failed or skipped group never stops the groups after it.

 @param effects - the outside world

 @param groups - groups in the order they run

 @returns one report per group

 @example
 ```ts
 const reports = await runDailyUpdate({ effects, groups: dailyUpdateGroups({ globalLockPath, },), },);
 ```
 */
export async function runDailyUpdate({
  effects,
  groups,
}: {
  readonly effects: DailyUpdateEffects;
  readonly groups: readonly UpdateGroup[];
},): Promise<readonly GroupReport[]> {
  /**
   What the groups did.
   */
  const reports = await runGroups({
    effects,
    groups,
  },);
  /**
   Every problem of every group.
   */
  const problems = groupProblems(reports,);
  if (problems.length > 0) {
    await effects.notify({
      title: 'Daily toolchain update needs a look',
      body: `${problems.join('\n\n',)}\n\nThe journal has the full output: journalctl --user --unit toolchain-daily-update`,
    },);
  }
  return reports;
}
