/**
 Running a command inside the guest.

 @packageDocumentation
 */

import {
  execFile,
  execFileSync,
} from 'node:child_process';
import { promisify, } from 'node:util';

/**
 Most a command may print.
 */
const OUTPUT_BOUND_BYTES = 268_435_456;

/* oxlint-disable typescript/strict-void-return -- node:util.promisify accepts execFile although execFile also returns a ChildProcess; only the promise and the child's input are used */
/**
 {@link execFile} giving a promise.
 */
const execFileAsync = promisify(execFile,);
/* oxlint-enable typescript/strict-void-return */

/**
 Runs a command and returns what it printed; a failing command throws with its own words. What it wrote to standard
 error is passed on.

 @param command - program
 
 @param args - its arguments

 @returns standard output

 @example
 ```ts
 await run({ command: 'uname', args: ['-r',], },);
 ```
 */
export async function run(
  {
    command,
    args,
  }: {
    readonly command: string;
    readonly args: readonly string[]
  },
): Promise<string> {
  /**
   The command under way.
   */
  const running = execFileAsync(
    command,
    [...args,],
    {
      encoding: 'utf8',
      maxBuffer: OUTPUT_BOUND_BYTES,
    },
  );
  // Nothing is typed into it: a program that reads finds the end at once.
  running.child
    .stdin
    ?.end();
  /**
   What it printed.
   */
  const {
    stdout,
    stderr,
  } = await running;
  process.stderr
    .write(stderr,);
  return stdout;
}

/**
 Runs a command like {@link run}, holding the event loop until it has ended. Only for a command given while the sound is
 being recorded: the recording's blocks are dated when the loop reads them, so letting it read during the command would
 date them differently. See `doc/synchronous-calls-in-the-imitated-storage-bench.md` of this package.

 @param command - program
 
 @param args - its arguments

 @returns standard output

 @example
 ```ts
 runHoldingEventLoop({ command: 'pw-link', args: ['--links',], },);
 ```
 */
export function runHoldingEventLoop(
  {
    command,
    args,
  }: {
    readonly command: string;
    readonly args: readonly string[]
  },
): string {
  // oxlint-disable-next-line no-restricted-syntax/no-sync -- the recording's blocks are dated when the event loop reads them; see doc/synchronous-calls-in-the-imitated-storage-bench.md
  return execFileSync(
    command,
    [...args,],
    {
      encoding: 'utf8',
      maxBuffer: OUTPUT_BOUND_BYTES,
    },
  );
}
