/**
 Runs `file-enforcer write --outputs local` once in a checkout, without a shell, and maps what it answered into a
 shape the session start can turn into at most one warning line.

 The words are fixed by this module: `--outputs local` regenerates only the outputs a `.gitignore` rule matches, so
 committed outputs are never written here.

 @module
 */

import {
  execFile,
} from 'node:child_process';
import {
  promisify,
} from 'node:util';
import { hasErrorCode, } from '@monochromatic-dev/type-guard-core/ts';

//region Constants

/**
 Program the session start runs from `PATH`.
 */
const FILE_ENFORCER_PROGRAM = 'file-enforcer';

/**
 Words that regenerate only the outputs a `.gitignore` rule matches, so committed outputs are never written here.
 */
const LOCAL_OUTPUT_WORDS = [
  'write',
  '--outputs',
  'local',
] as const;

/**
 How long one write may run before its answer is dropped.

 Measured 2026-12-16 in this checkout: 4.201 s cold, starting the per-worktree server, and 1.556 s warm. This bound is
 about seven times the cold figure and stays below the 45 s hook deadline, whose remaining room the daily update
 notice shares.
 */
export const LOCAL_GENERATED_FILES_TIMEOUT_MS = 30_000;

/**
 Bytes of `file-enforcer` output kept. A healthy run prints one result line; a failing run prints one error line per
 problem, and this bound only stops a runaway output filling memory.
 */
const OUTPUT_LIMIT_BYTES = 1_048_576;

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract. The generic `promisify(execFile)`
 form trips `strict-void-return` (`doc/troubleshooting/oxlint-promisify-void-return.md`).
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

//endregion Constants

//region Types

/**
 What one `file-enforcer` run answered, in the shape this module reads.
 */
export type LocalGeneratedFilesRun =
  | {
    /**
     The program ran and exited with a status, which is zero when it succeeded.
     */
    readonly ran: true;

    /**
     What the program exited with.
     */
    readonly status: number;

    /**
     What the program printed on standard output, where its JSON diagnostic lines go.
     */
    readonly stdout: string;

    /**
     What the program printed on standard error.
     */
    readonly stderr: string;
  }
    | {
    /**
     The program never ran to an exit: it was not found, it was stopped at the bound, or the operating system
     refused it.
     */
      readonly ran: false;

    /**
     What kept it from running, in one plain sentence.
     */
      readonly problem: string;
    };

/**
 How one write is started, which a test replaces with an answer of its own.
 */
export type RunFileEnforcer = (input: {
  /**
   The program to start.
   */
  readonly command: string;

  /**
   The words it is given.
   */
  readonly words: readonly string[];

  /**
   The checkout folder it runs in.
   */
  readonly folder: string;
},) => Promise<LocalGeneratedFilesRun>;

/**
 Whether a rejection carried an exit status, or the program never ran to an exit.
 */
type ExitStatusOf =
  | {
    readonly kind: 'exited';
    readonly status: number;
  }
    | { readonly kind: 'not-exited'; };

//endregion Types

//region Reading what a rejection carries

/**
 Reads a program's standard output or standard error from a rejection that carries one.

 @param error - the value the run rejected with

 @param field - the stream field to read

 @returns the text, or the empty string when the failure carries none

 @example
 ```ts
 streamTextOf({ error: Object.assign(new Error('x'), { stdout: 'line' }), field: 'stdout' }); // 'line'
 ```
 */
function streamTextOf({
  error,
  field,
}: {
  readonly error: unknown;
  readonly field: 'stdout' | 'stderr';
},): string {
  if ((typeof error) !== 'object')
    return '';
  if (error === null)
    return '';
  if (!(field in error))
    return '';
  /**
   The field's value, when it is text.
   */
  const value: unknown = Reflect.get(
    error,
    field,
  );
  return ((typeof value) === 'string') ? value : '';
}

/**
 Reads the numeric exit status a rejection carries, when the process ran to an exit.

 @param error - the value the run rejected with

 @returns the status, or that the program never ran to an exit

 @example
 ```ts
 exitStatusOf(Object.assign(new Error('x'), { code: 2 })); // { kind: 'exited', status: 2 }
 ```
 */
function exitStatusOf(error: unknown,): ExitStatusOf {
  if ((typeof error) !== 'object')
    return { kind: 'not-exited', };
  if (error === null)
    return { kind: 'not-exited', };
  if (!('code' in error))
    return { kind: 'not-exited', };
  if ((typeof error.code) !== 'number')
    return { kind: 'not-exited', };
  return {
    kind: 'exited',
    status: error.code,
  };
}

/**
 Says in one plain sentence what kept the program from running to an exit.

 @param error - the value the run rejected with

 @returns the problem, which names the missing program or the bound that stopped it

 @example
 ```ts
 startFailureOf(Object.assign(new Error('spawn file-enforcer ENOENT'), { code: 'ENOENT' }));
 // 'file-enforcer was not found on PATH'
 ```
 */
function startFailureOf(error: unknown,): string {
  if (((typeof error) === 'object') && (error !== null)) {
    if (('killed' in error) && (error.killed === true))
      return `file-enforcer did not finish within ${String(LOCAL_GENERATED_FILES_TIMEOUT_MS,)} ms`;
    if (hasErrorCode({
      error,
      code: 'ETIMEDOUT',
    },))
      return `file-enforcer did not finish within ${String(LOCAL_GENERATED_FILES_TIMEOUT_MS,)} ms`;
    if (hasErrorCode({
      error,
      code: 'ENOENT',
    },))
      return 'file-enforcer was not found on PATH';
    if (('message' in error) && ((typeof error.message) === 'string'))
      return error.message;
  }
  return String(error,);
}

//endregion Reading what a rejection carries

/**
 Runs `file-enforcer write --outputs local` in a checkout without a shell and waits for it to end or meet its bound.

 @param command - the program to start

 @param words - the words it is given

 @param folder - the checkout folder it runs in

 @param timeoutMs - how long the program may run before it is stopped, which a test shortens

 @returns what the run answered, never thrown

 @example
 ```ts
 const answer = await runFileEnforcer({ command: 'file-enforcer', words: ['write', '--outputs', 'local'], folder: '/repo' });
 ```
 */
export async function runFileEnforcer({
  command,
  words,
  folder,
  timeoutMs = LOCAL_GENERATED_FILES_TIMEOUT_MS,
}: {
  readonly command: string;
  readonly words: readonly string[];
  readonly folder: string;
  readonly timeoutMs?: number;
},): Promise<LocalGeneratedFilesRun> {
  try {
    /**
     What the program answered before exiting zero.
     */
    const result = await promisifyExecFile(execFile,)(
      command,
      [...words,],
      {
        cwd: folder,
        maxBuffer: OUTPUT_LIMIT_BYTES,
        timeout: timeoutMs,
        windowsHide: true,
      },
    );
    return {
      ran: true,
      status: 0,
      stdout: result.stdout,
      stderr: result.stderr,
    };
  }
  catch (error) {
    /**
     The exit status, when the program ran to an exit.
     */
    const exit = exitStatusOf(error,);
    if (exit.kind === 'exited') {
      return {
        ran: true,
        status: exit.status,
        stdout: streamTextOf({
          error,
          field: 'stdout',
        },),
        stderr: streamTextOf({
          error,
          field: 'stderr',
        },),
      };
    }
    return {
      ran: false,
      problem: startFailureOf(error,),
    };
  }
}

export {
  FILE_ENFORCER_PROGRAM,
  LOCAL_OUTPUT_WORDS,
};
