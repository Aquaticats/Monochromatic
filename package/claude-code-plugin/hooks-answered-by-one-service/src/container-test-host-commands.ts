/**
 What a program run on the host in the container proof answers, and the sentence one failed step reports.

 @module
 */

import {
  execFile,
} from 'node:child_process';
import {
  promisify,
} from 'node:util';

/**
 `execFile` with a promise result, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs a program without a shell and waits for it to end.
 */
const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

/**
 How long one `podman` call may take before it is stopped, in milliseconds.
 */
export const PODMAN_BOUND_MILLISECONDS = 600_000;

/**
 Bytes in one mebibyte, which sizes the output buffer of a command.
 */
const BYTES_PER_MEBIBYTE = 1_048_576;

/**
 Mebibytes of output a command may print before its buffer is full.
 */
const COMMAND_OUTPUT_MEBIBYTES = 16;

/**
 What one command answered.
 */
export type Answer = {
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
};

/**
 One step that did not reach what it needs.
 */
export class StepFailedError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'StepFailedError';
}

/**
 Reads one field of a caught value, which an error object carries.

 @param value - the caught value

 @param key - the field's name

 @returns the field's value, as anything

 @example
 ```ts
 const code = fieldOf({ value: error, key: 'code', });
 ```
 */
function fieldOf({
  value,
  key,
}: {
  readonly value: unknown;
  readonly key: string;
},): unknown {
  if (((typeof value) !== 'object') || (value === null)) {
    return undefined;
  }
  return Reflect.get(
    value,
    key,
  );
}

/**
 Reads a field that should hold text.

 @param value - the field's value

 @returns the text, or empty text when the field holds anything else

 @example
 ```ts
 const shown = textOf(fieldOf({ value: error, key: 'stderr', },),);
 ```
 */
function textOf(value: unknown,): string {
  return ((typeof value) === 'string') ? value : '';
}

/**
 Runs one program on the host and answers what it printed and its status, without throwing for a non-zero status.

 @param program - the program to run

 @param args - its arguments

 @param timeoutMilliseconds - the bound on the call

 @param environment - variables added to the inherited environment

 @returns status, standard output and standard error

 @throws StepFailedError when the program could not be started or passed the bound

 @example
 ```ts
 const answer = await runOnHost({ program: 'podman', args: ['--version',], },);
 ```
 */
export async function runOnHost({
  program,
  args,
  timeoutMilliseconds = PODMAN_BOUND_MILLISECONDS,
  environment,
}: {
  readonly program: string;
  readonly args: readonly string[];
  readonly timeoutMilliseconds?: number;
  readonly environment?: Readonly<Record<string, string>>;
},): Promise<Answer> {
  try {
    /**
     What the command printed, once it ended.
     */
    const done = await execFileAsync(
      program,
      [...args,],
      {
        encoding: 'utf8',
        maxBuffer: COMMAND_OUTPUT_MEBIBYTES * BYTES_PER_MEBIBYTE,
        timeout: timeoutMilliseconds,
        ...(environment === undefined ? {} : { env: {
          ...process.env,
          ...environment,
        }, }),
      },
    );
    return {
      status: 0,
      stdout: textOf(done.stdout,),
      stderr: textOf(done.stderr,),
    };
  }
  catch (error) {
    /**
     The status the failed command carried, when it carried one.
     */
    const code = fieldOf({
      value: error,
      key: 'code',
    },);
    if ((typeof code) === 'number') {
      return {
        status: code,
        stdout: textOf(fieldOf({
          value: error,
          key: 'stdout',
        },),),
        stderr: textOf(fieldOf({
          value: error,
          key: 'stderr',
        },),),
      };
    }
    throw new StepFailedError(
      `${program} ${args.join(' ',)} could not run: ${textOf(fieldOf({
        value: error,
        key: 'message',
      },),)}`,
      { cause: error, },
    );
  }
}

/**
 Says one step did not reach what it needs, naming its command and both streams.

 @param what - what failed, in plain words

 @param answer - what the command answered

 @throws StepFailedError always

 @example
 ```ts
 requireSuccess({ what: 'starting the container', answer, },);
 ```
 */
export function requireSuccess({
  what,
  answer,
}: {
  readonly what: string;
  readonly answer: Answer;
},): void {
  if (answer.status !== 0) {
    throw new StepFailedError(
      `${what} failed with status ${String(answer.status,)}: ${answer.stderr || answer.stdout}`,
    );
  }
}
