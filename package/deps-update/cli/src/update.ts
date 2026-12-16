/**
 Runs the real `pnpm update --recursive --no-save`, showing pnpm's output
 live while keeping a copy of stderr to classify a failure.

 @module
 */

import spawn, { SubprocessError, } from 'nano-spawn';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

/**
 Module logger for the update run.
 */
const l = tagged({ tag: 'deps-update/update', },);

//region Types

/**
 Update outcome: success, or failure with pnpm's stderr for classification.
 */
export type UpdateOutcome =
  | {
    /**
     pnpm exited 0.
     */
    readonly ok: true;
  }
    | {
    /**
     pnpm exited nonzero.
     */
      readonly ok: false;
      readonly failure: 'exited';
      readonly exitCode: number;
    /**
     pnpm's standard error, line-joined.
     */
      readonly stderr: string;
    }
    | {
    /**
     pnpm was killed by a signal.
     */
      readonly ok: false;
      readonly failure: 'signaled';
      readonly signalName: string;
    /**
     pnpm's standard error, line-joined.
     */
      readonly stderr: string;
    }
    | {
    /**
     pnpm could not be started at all.
     */
      readonly ok: false;
      readonly failure: 'not-started';
    /**
     Why the spawn failed, such as the operating system's ENOENT message.
     */
      readonly reason: string;
    /**
     pnpm's standard error, line-joined; empty because it never started.
     */
      readonly stderr: string;
    };

/**
 Failure outcome of a pnpm update.
 */
export type FailedUpdateOutcome = Extract<UpdateOutcome, { readonly ok: false }>;

//endregion Types

//region Constants

/**
 Arguments of the update this task wraps.
 */
export const UPDATE_ARGS = [
  'update',
  '--recursive',
  '--no-save',
] as const;

/**
 pnpm diagnostic code for the strict-gate refusal under `--no-save`.
 */
export const STRICT_REQUIRES_SAVE_CODE = 'ERR_PNPM_STRICT_MIN_RELEASE_AGE_REQUIRES_SAVE';

//endregion Constants

//region Run

/**
 Runs the update with inherited stdin/stdout and tee'd stderr.

 @param cwd - workspace root

 @param command - executable to run; tests pass a fake pnpm

 @param commandArgs - leading arguments before {@link UPDATE_ARGS}; tests use it to run a script through `node`

 @returns success, or failure with captured stderr

 @throws Error when stderr iteration fails for a reason other than pnpm's exit

 @example
 ```ts
 const outcome = await runUpdate({ cwd: '/repo', command: 'pnpm', commandArgs: [] });
 ```
 */
export async function runUpdate({
  cwd,
  command,
  commandArgs,
}: {
  readonly cwd: string;
  readonly command: string;
  readonly commandArgs: readonly string[];
},): Promise<UpdateOutcome> {
  /**
   Logger tagged with this function.
   */
  const rl = tagged({
    tag: runUpdate.name,
    l,
  },);
  rl.info(`${command} ${[
    ...commandArgs,
    ...UPDATE_ARGS,
  ].join(' ',)} (cwd ${cwd})`,);
  /**
   Live subprocess; stderr stays piped so it can be both shown and kept.
   */
  const subprocess = spawn(
    command,
    [
      ...commandArgs,
      ...UPDATE_ARGS,
    ],
    {
      cwd,
      stdin: 'inherit',
      stdout: 'inherit',
    },
  );
  // Streaming lines arrive one at a time; an accumulator is the only way to
  // keep them while forwarding each immediately.
  /**
   Captured stderr lines.
   */
  const lines: string[] = [];
  try {
    for await (const line of subprocess.stderr) {
      // Raw console: this is pnpm's own output, forwarded verbatim.
      console.error(line,);
      lines.push(line,);
    }
    rl.info('pnpm update succeeded',);
    return { ok: true, };
  }
  catch (error) {
    if (!(error instanceof SubprocessError))
      throw error;
    /**
     pnpm's standard error, line-joined.
     */
    const stderr = lines.join('\n',);
    if (error.exitCode !== undefined) {
      rl.info(`pnpm update failed (exit ${String(error.exitCode,)})`,);
      return {
        ok: false,
        failure: 'exited',
        exitCode: error.exitCode,
        stderr,
      };
    }
    if (error.signalName !== undefined) {
      rl.info(`pnpm update was terminated by signal ${error.signalName}`,);
      return {
        ok: false,
        failure: 'signaled',
        signalName: error.signalName,
        stderr,
      };
    }
    /**
     Why the spawn failed: the operating system's own message when it gave one.
     */
    /**
     Spawn error the subprocess wrapper kept as the cause.
     */
    const cause: unknown = error.cause;
    /**
     Why the spawn failed.
     */
    const reason = Error.isError(cause,) ? cause.message : error.message;
    rl.info(`pnpm update could not start: ${reason}`,);
    return {
      ok: false,
      failure: 'not-started',
      reason,
      stderr,
    };
  }
}

//endregion Run

//region Failure description

/**
 Describe a failed update for a person, naming the exit status, the signal or the spawn error and its remediation.

 @param failure - failed update outcome

 @returns one sentence naming what happened and what to do

 @example
 ```ts
 describeUpdateFailure({ ok: false, failure: 'not-started', reason: 'spawn pnpm ENOENT', stderr: '' });
 ```
 */
export function describeUpdateFailure(failure: FailedUpdateOutcome,): string {
  if (failure.failure === 'exited') {
    return `pnpm update --recursive --no-save failed (exit ${String(failure.exitCode,)}); see pnpm's output above.`;
  }
  if (failure.failure === 'signaled') {
    return `pnpm update --recursive --no-save failed: terminated by signal ${failure.signalName}; see pnpm's output above.`;
  }
  return `pnpm update --recursive --no-save could not start pnpm: ${failure.reason}. `
    + `Check that pnpm is installed and on the search path, then rerun.`;
}

//endregion Failure description
