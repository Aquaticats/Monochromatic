/**
 Runs the programs in the daily update fixture and captures their status and output.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { text, } from 'node:stream/consumers';

/**
 Upper bound that stops a broken fixture from hanging verification.
 */
const WHOLE_PATH_TIMEOUT_MS = 180_000;

/**
 Runs a program to its end and returns its status and output.

 @param program - program name or path

 @param args - arguments

 @param directory - working directory

 @param environment - process environment

 @returns the exit status and the text of both output streams

 @throws Error when the program runs past the fixture's bound

 @example
 ```ts
 const { exitCode, } = await run({ program: 'git', args: ['status',], directory: '/r', environment: {}, },);
 ```
 */
export async function run({
  program,
  args,
  directory,
  environment,
}: {
  readonly program: string;
  readonly args: readonly string[];
  readonly directory: string;
  readonly environment: NodeJS.ProcessEnv;
},): Promise<{
  readonly exitCode: number;
  readonly stdout: string;
  readonly stderr: string
}> {
  /**
   The process, stopped when it runs past the bound.
   */
  const child = spawn(
    program,
    [...args,],
    {
      cwd: directory,
      env: environment,
      timeout: WHOLE_PATH_TIMEOUT_MS,
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  // Reading both streams to their end while waiting for the exit keeps a full pipe from stalling the child.
  /**
   Both output streams, read to their end.
   */
  const [stdout, stderr,] = await Promise.all([
    text(child.stdout,),
    text(child.stderr,),
    once(
      child,
      'close',
    ),
  ],);
  return {
    exitCode: child.exitCode ?? (-1),
    stdout,
    stderr,
  };
}
