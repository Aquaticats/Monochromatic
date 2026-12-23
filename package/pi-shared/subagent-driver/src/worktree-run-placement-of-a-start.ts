/**
 The placement one worktree start gives itself when no caller chose one beforehand: the first open pool of the owner's order, the
 pool the run's own pair names, or the refusal of a pool that takes no new run.

 Kept in a file of its own so the start sequence reads as the sequence and not as the counting it begins with.

 @module
 */

import { poolPlacementOfAWorktreeLaunch, } from './pool-placement-of-a-worktree-launch.ts';
import type { RunCommand, } from './run-command.ts';
import type {
  WorktreeStartOptions,
  WorktreeStartPlacement,
} from './worktree-start-request.ts';
import { isAboveTheTaskTimeLimit, } from './the-time-limit-of-one-task.ts';

/**
 What placing the run answered: where it goes and the lines to print, or the status and sentence this start is refused with.
 */
export type WorktreeRunPlacementRead =
  | {
    /**
     The placement the run takes.
     */
    readonly placement: WorktreeStartPlacement;
  }
    | {
    /**
     The refusal of a closed pool, no pool with room, or a setting or unit listing this start cannot read.
     */
      readonly refused: {
        /**
         The status the command exits with.
         */
        readonly status: number;

        /**
         The sentence the refusal is printed with.
         */
        readonly message: string;
      };
    };

/**
 Places one run whose caller chose no pool beforehand, carrying the wall clock a slower pool stretched and the task-time-limit
 exception that clock needs.

 @param options - the run's typed settings, whose provider, model and wall clock name the pool requested

 @param session - the session file the run resumes, when it resumes one

 @param environment - the environment the start reads pool limits and keys from

 @param processFolder - the folder holding one entry per process

 @param run - how a command is run

 @returns the placement, or the refusal this start ends with

 @example
 ```ts
 const read = await worktreeRunPlacementOfAStart({ options, environment: process.env, processFolder: '/proc', run: runCommandWithChildProcess, },);
 ```
 */
export async function worktreeRunPlacementOfAStart({
  options,
  session,
  environment,
  processFolder,
  run,
}: {
  readonly options: WorktreeStartOptions;
  readonly session?: string;
  readonly environment: Readonly<NodeJS.ProcessEnv>;
  readonly processFolder: string;
  readonly run: RunCommand;
},): Promise<WorktreeRunPlacementRead> {
  /**
   What the pool placement answered.
   */
  const decided = await poolPlacementOfAWorktreeLaunch({
    provider: options.provider,
    model: options.model,
    namedByTheCommandLine: options.namedByTheCommandLine,
    resumes: session !== undefined,
    runName: options.name,
    wallSeconds: options.wallSeconds,
    environment,
    checkoutFolder: options.checkoutFolder,
    processFolder,
    run,
  },);
  if (decided.took === 'no-run') {
    return {
      refused: {
        status: decided.status,
        message: decided.message,
      },
    };
  }
  return {
    placement: {
      provider: decided.provider,
      model: decided.model,
      wallSeconds: decided.wallSeconds,
      // A pool that answers more slowly stretches a wall clock the caller's own command line was within, so the exception travels
      // with the stretched clock to the driver's unit; a caller's own exception stands either way.
      noEnforceTaskTimeLimit: options.noEnforceTaskTimeLimit
        || isAboveTheTaskTimeLimit(decided.wallSeconds,),
      lines: decided.lines,
    },
  };
}
