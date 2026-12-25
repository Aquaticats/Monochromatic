/**
 Running one `run` command wrapped in the guest measurement and reading its
 metrics back through a second guest command, leaving the first command's answer
 unchanged.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type { ExecResult, } from '../../exec.ts';
import { shellLineFromWords, } from '../../exec-shell.ts';
import { SSH_CONNECTION_FAILED_EXIT_STATUS, } from '../ssh-connection-failed-status.ts';
import { runOneShotGuestScript, } from './guest-metrics.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Shell line that reads the metrics file the wrapper wrote, printing nothing
 when the guest kept none.
 */
export const RUN_METRICS_READ_COMMAND = `cat "\${HOME:-/tmp}/.mvm-run-metrics" 2>/dev/null || true`;

//endregion Constants

//region Measured exec

/**
 Where the guest's metrics file is read from after one command.

 @param execute - the backend's exec operation

 @param name - machine name without mvm's prefix

 @returns the metrics text, or undefined when it could not be read
 */
async function readMetrics({
  execute,
  name,
}: {
  readonly execute: (args: {
    readonly name: string;
    readonly words: readonly string[];
  },) => Promise<ExecResult>;
  readonly name: string;
},): Promise<{ readonly text?: string }> {
  try {
    /**
     Answer of the command that reads the metrics file.
     */
    const answer = await execute({
      name,
      words: [RUN_METRICS_READ_COMMAND,],
    },);
    return { text: answer.stdout, };
  }
  catch (error: unknown) {
    tagged({
      tag: readMetrics.name,
      l,
    },)
      .debug(`could not read the guest metrics of ${name}: ${caughtValueText(error,)}`,);
    return {};
  }
}

/**
 Runs one `run` command measured on the machine and reads its metrics back.

 @param execute - the backend's exec operation

 @param name - machine name without mvm's prefix

 @param words - the caller's command words

 @returns the command's own result and, when the machine was reached and the text readable, the metrics text

 @example
 ```ts
 const { result, metricsText } = await execWithGuestMetrics({ execute, name: 'ephemeral-1', words: ['true'] });
 ```
 */
export async function execWithGuestMetrics({
  execute,
  name,
  words,
}: {
  readonly execute: (args: {
    readonly name: string;
    readonly words: readonly string[];
  },) => Promise<ExecResult>;
  readonly name: string;
  readonly words: readonly string[];
},): Promise<{
  readonly metricsText?: string;
  readonly result: ExecResult;
}> {
  /**
   The shell line the caller's words build, before measurement wraps it.
   */
  const commandLine = shellLineFromWords({
    osFamily: 'linux',
    words,
  },);
  /**
   Command result of the wrapped line; its streams and status are unchanged.
   */
  const result = await execute({
    name,
    words: [runOneShotGuestScript(commandLine,),],
  },);
  // A connection that failed for the command would fail again for the metrics, after another wait.
  if (result.exitCode === SSH_CONNECTION_FAILED_EXIT_STATUS)
    return { result, };
  /**
   Metrics text the guest left, when it left any.
   */
  const { text: metricsText, } = await readMetrics({
    execute,
    name,
  },);
  return {
    ...(metricsText === undefined ? {} : { metricsText, }),
    result,
  };
}

//endregion Measured exec
