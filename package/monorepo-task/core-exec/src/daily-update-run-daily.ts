/**
 Runs every group and tells the owner about anything that went wrong, in one notification.

 @module
 */

import type { UpdateGroup, } from './daily-update-plan.ts';
import {
  pantsLeftoversSummary,
  removeOldPantsLeftovers,
} from './daily-update-pants-leftovers.ts';
import { runGroups, } from './daily-update-run.ts';
import type {
  DailyUpdateEffects,
  GroupReport,
} from './daily-update-run-types.ts';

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
   What the removal of old Pants run leftovers did.
   */
  const pantsLeftovers = await removeOldPantsLeftovers({ repository: effects.repository, },);
  effects.log(pantsLeftoversSummary(pantsLeftovers),);
  for (const failure of pantsLeftovers.failures)
    effects.log(`Pants leftovers: ${failure}`,);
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
