/**
 Runs one program to its end, capturing standard output and standard error apart.

 @module
 */

import { spawn, } from "node:child_process";
import { once, } from "node:events";
import { text, } from "node:stream/consumers";

/**
 Exit status of a program the shell cannot find, as `bash` reports it.
 */
const NOT_FOUND_STATUS = 127;

/**
 What one program wrote and ended with.
 */
type ProgramAnswer = {
  readonly exitStatus: number;
  readonly stdout: string;
  readonly stderr: string
};

/**
 Runs one program to its end, capturing both output streams.

 @param program - program name or path

 @param args - arguments after the program's name

 @param cwd - folder the program runs in

 @param environment - the environment the program gets

 @param shell - whether a shell runs the program name as a command line

 @param input - text for the program's standard input, when one is given

 @returns the exit status and both output streams

 @example
 ```ts
 await run({ program: 'git', args: ['status'], cwd: '/r', environment: process.env });
 ```
 */
export async function run({
  program,
  args,
  cwd,
  environment,
  shell = false,
  input,
}: {
  readonly program: string;
  readonly args: readonly string[];
  readonly cwd: string;
  readonly environment: NodeJS.ProcessEnv;
  readonly shell?: boolean;
  readonly input?: string
},): Promise<ProgramAnswer> {
  /**
   The started process.
   */
  const child = spawn(
    program,
    [...args,],
    {
      cwd,
      env: environment,
      shell,
      stdio: [
        'pipe',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   The input stream, or nothing when the caller gave no input.
   */
  const inputStream = child.stdin;
  if (inputStream !== null) {
    inputStream.on(
      'error',
      function ignoresClosedInput() {
        // A child that exits before reading its input closes the pipe; its status below says how it ended.
      },
    );
    inputStream.end(input,);
  }
  try {
    /**
     Both output streams and the exit.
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
      exitStatus: child.exitCode ?? NOT_FOUND_STATUS,
      stdout,
      stderr,
    };
  }
  catch (error) {
    return {
      exitStatus: NOT_FOUND_STATUS,
      stdout: '',
      stderr: `could not start ${program}: ${String(error,)}`,
    };
  }
}
