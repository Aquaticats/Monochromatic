/**
 The entry of a batch list that starts one round: the name, the branch and the prompt the caller gives, the limits it names, and
 the provider and model this package starts such rounds with when the caller names none.

 Two commands build a round's entry and both build it here, so a round's entry has one shape in the package: the command that
 writes a prompt out of a frame and the command that writes the prompts and batches of a file of briefs. A limit the caller leaves
 out stays out, because a limit that is not named is the launcher's own default rather than a number a command invented.

 The two other places that build an entry keep their own building, and neither is this one: a resume spreads the finished round's
 entry and changes its prompt and session, and a review's fix is written before its brief is read.

 @module
 */

import type { BatchEntry, } from './batch-list.ts';
import { RUN_DEFAULTS, } from './run-settings-of-one-run.ts';

/**
 What one round's entry is built from.
 */
export type RoundEntryRequest = {
  /**
   The run's name.
   */
  readonly name: string;

  /**
   The branch the run's work goes on.
   */
  readonly branch: string;

  /**
   The prompt the run reads, as a name under the runs folder or as a path.
   */
  readonly prompt: string;

  /**
   The provider the run asks for, or empty text for the virtual writer's.
   */
  readonly provider?: string;

  /**
   The model the run asks for, which only the caller naming a provider gives.
   */
  readonly model?: string;

  /**
   The processor share the run's unit gets, when the caller names one, as a percentage of one processor.
   */
  readonly cpuPercent?: number;

  /**
   The memory the run's unit may hold, when the caller names it.
   */
  readonly memory?: string;

  /**
   The number of tasks the run's unit may hold, when the caller names it.
   */
  readonly tasks?: number;

  /**
   How long the run may last, in seconds, when the caller names it.
   */
  readonly wall?: number;
};

/**
 Reads the entry of the batch list that starts one round.

 @param request - the round's name, branch and prompt, the provider and model it asks for, and the limits the caller names

 @returns the entry the batch list holds

 @example
 ```ts
 const entry = entryOfARound({ name: 'a', branch: 'feat/a', prompt: 'a-prompt.md' },);
 ```
 */
export function entryOfARound(request: RoundEntryRequest,): BatchEntry {
  /**
   The provider the run asks for, or empty text for the virtual writer's.
   */
  const provider = request.provider ?? '';
  /**
   The writer pair the entry names when the caller names no provider.
   */
  const { writer, } = RUN_DEFAULTS;
  return {
    name: request.name,
    branch: request.branch,
    prompt: request.prompt,
    ...((provider === '')
      ? {
        provider: writer.provider,
        model: writer.model,
      }
      : {
        provider,
        model: request.model ?? '',
      }),
    ...((request.cpuPercent === undefined) ? {} : { cpuPercent: request.cpuPercent, }),
    ...((request.tasks === undefined) ? {} : { tasks: request.tasks, }),
    ...((request.wall === undefined) ? {} : { wall: request.wall, }),
    ...((request.memory === undefined) ? {} : { memory: request.memory, }),
  };
}
