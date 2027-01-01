/**
 Reads why a waiting brief's launcher did not start its agent, using the shared reading of a failed launcher's output and the
 waiting-brief starter's own failed-agent line.

 @module
 */

import {
  LAUNCHER_SECONDS,
  reasonInAFailedLauncher,
} from './a-pass-of-held-batches.ts';
import { FAILED_AGENT_LINE, } from './filling-each-place-of-a-waiting-queue.ts';
import type { CommandOutput, } from './run-command.ts';

/**
 What a waiting brief's start ended as.
 */
export type WaitingBriefStartEnding = {
  /**
   Why the start failed, or nothing when it started its agent.
   */
  readonly reason?: string;
};

/**
 Reads why a launcher's start failed, or nothing when it started its brief.

 The reason is the launcher's own `FAILED TO START:` line when it printed one, then a brief whose agent never started as the
 waiting-brief starter writes it, then the shared reading of a failed launcher's output. A launcher this command ended by its own
 bound is named as such.

 @param output - what the launcher printed and how it ended

 @returns why the start failed, or an object naming no reason when it did not

 @example
 ```ts
 const ended = failedWaitingBriefStartOf({ output });
 ```
 */
export function failedWaitingBriefStartOf({ output, }: { readonly output: CommandOutput },): WaitingBriefStartEnding {
  /**
   Both streams of the launcher, as the log file keeps them.
   */
  const combined = `${output.stdout}${output.stderr}`;
  /**
   The line the waiting-brief starter writes for an agent that never started.
   */
  const failedAgentLine = combined
    .split('\n',)
    .find(function saysAnAgentFailed(line,) {
      return line.includes(FAILED_AGENT_LINE,);
    },);
  /**
   Whether this start failed.
   */
  const failed = (output.status !== 0)
    || (output.problem !== undefined)
    || (output.killedByItsOwnBound === true)
    || (failedAgentLine !== undefined);
  if (!failed) {
    return {};
  }
  if (output.killedByItsOwnBound === true) {
    return { reason: `the launcher was still running after ${String(LAUNCHER_SECONDS,)} seconds, so this command ended it`, };
  }
  if ((output.problem !== undefined) && (combined.trim() === '')) {
    return { reason: output.problem, };
  }
  /**
   The shared reading of what a failed launcher printed.
   */
  const reason = reasonInAFailedLauncher({
    status: output.status,
    stdout: output.stdout,
    stderr: output.stderr,
  },);
  if ((failedAgentLine !== undefined) && (!reason.startsWith('FAILED TO START:',))) {
    return { reason: failedAgentLine.trim(), };
  }
  return { reason, };
}
