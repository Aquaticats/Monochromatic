/**
 The Git command a move runs, its output and its tail.
 */

import { execFile, } from 'node:child_process';
import { promisify, } from 'node:util';
import type { MoveOptions, } from './native-source-folder-move-types.ts';

/**
 `execFile` with a promise result, typed through Node's own adapter contract, as `bin/native-gate-run.ts` runs its own
 commands.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs one program without a shell and waits for it to end.
 */
export const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

/**
 Largest stdout or stderr one command of the move may print before it is cut off: 64 MiB, the bound this step carried
 before the Oxlint round, as `package/test-container/core/src/native-verification-process.ts` bounds its own captured commands.
 */
export const OUTPUT_LIMIT_BYTES = 67_108_864;

/**
 How many lines of a command's own output a refusal names.
 */
const OUTPUT_TAIL_LINES = 20;

/**
 Runs one `git` command in the repository, with the environment the move was given.

 @param options - the move's own words

 @param args - the words one git command is given

 @returns what the command wrote to its standard output, trimmed

 @throws Error when `git` exits nonzero, with what it wrote to its error stream

 @example
 ```ts
 await git({ options, args: ['rev-parse', 'HEAD'] });
 ```
 */
export async function git({
  options,
  args,
}: {
  readonly options: MoveOptions;
  readonly args: readonly string[];
},): Promise<string> {
  try {
    /**
     What the command wrote to its standard output.
     */
    const { stdout, } = await execFileAsync(
      'git',
      [...args,],
      {
        cwd: options.repositoryRoot,
        env: options.gitEnvironment,
        maxBuffer: OUTPUT_LIMIT_BYTES,
      },
    );
    return stdout.trim();
  }
  catch (caught) {
    throw new Error(
      `git ${args.join(' ',)} exited ${String(exitCodeOf({ caught, },),)}: ${stderrOf({ caught, },)}`,
      { cause: caught, },
    );
  }
}

/**
 One field of a value the kernel or Node answered with.

 @param value - the value to read

 @param name - the field's own name

 @returns the field, or nothing when the value carries none

 @example
 ```ts
 fieldOf({ value: caught, name: 'code' });
 ```
 */
function fieldOf({
  value,
  name,
}: {
  readonly value: unknown;
  readonly name: string;
},): unknown {
  return ((typeof value) === 'object') && (value !== null) ? Reflect.get(
    value,
    name,
  ) : undefined;
}

/**
 The status one finished command exited with, and 1 for a start that never happened.

 @param caught - the value `execFileAsync` rejected with

 @returns the status the value carries, or 1 when it carries none

 @example
 ```ts
 exitCodeOf({ caught });
 ```
 */
export function exitCodeOf({ caught, }: { readonly caught: unknown; },): number {
  /**
   The status the value carries, when it carries one.
   */
  const code: unknown = fieldOf({
    value: caught,
    name: 'code',
  },);
  return (typeof code) === 'number' ? code : 1;
}

/**
 What one finished command wrote to its standard error stream.

 @param caught - the value `execFileAsync` rejected with

 @returns the error stream's text, and the empty string when the value carries none

 @example
 ```ts
 stderrOf({ caught });
 ```
 */
function stderrOf({ caught, }: { readonly caught: unknown; },): string {
  /**
   The error stream the value carries, when it carries one.
   */
  const stderr: unknown = fieldOf({
    value: caught,
    name: 'stderr',
  },);
  return (typeof stderr) === 'string' ? stderr : '';
}

/**
 The last lines one finished command printed, which a refusal names instead of its whole answer.

 @param caught - the value `execFileAsync` rejected with

 @returns the last lines of both streams, joined

 @example
 ```ts
 printedTailOf({ caught });
 ```
 */
export function printedTailOf({ caught, }: { readonly caught: unknown; },): string {
  /**
   What the value printed on its standard output stream.
   */
  const stdout: unknown = fieldOf({
    value: caught,
    name: 'stdout',
  },);
  return `${(typeof stdout) === 'string' ? stdout : ''}\n${stderrOf({ caught, },)}`.split('\n',)
    .slice(-OUTPUT_TAIL_LINES,)
    .join('\n',);
}
