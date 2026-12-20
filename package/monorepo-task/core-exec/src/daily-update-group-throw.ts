/**
 A throw from one daily-update group turned into that group's failure, with its files put back where the group found
 them.

 @module
 */

import type { FileText, } from './daily-update-file-absence.ts';
import type { UpdateGroup, } from './daily-update-plan.ts';
import { restoreFiles, } from './daily-update-restore-files.ts';
import type {
  DailyUpdateEffects,
  GroupReport,
} from './daily-update-run-types.ts';

/**
 Turns a throw from a group's steps into that group's failure: nothing is landed, and the group's files go back to the
 state they had before it began.

 @param effects - the outside world

 @param group - the group

 @param snapshot - the state each of the group's files had before it began

 @param baseHead - the branch head the snapshot was taken at

 @param error - what was thrown

 @returns the failure report, naming the group and what was thrown

 @example
 ```ts
 const report = await groupThrew({ effects, group, snapshot, baseHead, error, },);
 ```
 */
export async function groupThrew({
  effects,
  group,
  snapshot,
  baseHead,
  error,
}: {
  readonly effects: DailyUpdateEffects;
  readonly group: UpdateGroup;
  readonly snapshot: ReadonlyMap<string, FileText>;
  readonly baseHead: string;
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
      baseHead,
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
    failedSteps: [],
  };
}
