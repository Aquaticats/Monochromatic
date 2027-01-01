/**
 The typed start a wake repeats: the run's settings without its prompt and run number, the placement it took and the shared start
 sequence that starts it again.

 The helper exists so the one start sequence stays within the lines a module is allowed while the wake request it hands to finishing
 reads as one typed value.

 @module
 */

import type { WorktreeLauncherOptions, } from './parse-worktree-launcher-options.ts';
import type {
  WorktreeStartPlacement,
  WorktreeWakeStart,
} from './worktree-start-request.ts';

/**
 Builds the typed wake one run's launcher passes to the step that finishes it.

 @param options - the run's settings, of which the wake keeps all but its prompt and run number

 @param placement - the provider, model, wall clock and task-time-limit exception this run took

 @param start - the shared start sequence the wake calls again

 @returns the typed wake

 @example
 ```ts
 const wake = wakeStartOfARun({ options, placement, start: startAPiRunInAWorktree, },);
 ```
 */
export function wakeStartOfARun({
  options,
  placement,
  start,
}: {
  readonly options: Pick<
    WorktreeLauncherOptions,
    | 'name'
      | 'branch'
      | 'base'
      | 'cpuPercent'
      | 'memory'
      | 'taskCount'
      | 'turnCap'
      | 'idleSeconds'
      | 'lastStretchSeconds'
      | 'reportReserveSeconds'
      | 'runsFolder'
      | 'checkoutFolder'
      | 'waitForTheGitWrapper'
    >;
  readonly placement: WorktreeStartPlacement;
  readonly start: WorktreeWakeStart['start'];
},): WorktreeWakeStart {
  return {
    options: {
      name: options.name,
      branch: options.branch,
      base: options.base,
      cpuPercent: options.cpuPercent,
      memory: options.memory,
      taskCount: options.taskCount,
      ...((options.turnCap === undefined) ? {} : { turnCap: options.turnCap }),
      idleSeconds: options.idleSeconds,
      ...((options.lastStretchSeconds === undefined) ? {} : { lastStretchSeconds: options.lastStretchSeconds }),
      ...((options.reportReserveSeconds === undefined) ? {} : { reportReserveSeconds: options.reportReserveSeconds }),
      runsFolder: options.runsFolder,
      checkoutFolder: options.checkoutFolder,
      waitForTheGitWrapper: options.waitForTheGitWrapper,
    },
    placement: {
      provider: placement.provider,
      model: placement.model,
      wallSeconds: placement.wallSeconds,
      noEnforceTaskTimeLimit: placement.noEnforceTaskTimeLimit,
      lines: [],
    },
    start,
  };
}
