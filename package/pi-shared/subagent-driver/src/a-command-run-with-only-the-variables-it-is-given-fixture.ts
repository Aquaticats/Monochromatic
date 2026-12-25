/**
 Runs one program with exactly the environment it is given, and answers what it printed and how it ended, for the tests that start a
 command of this package as a user's shell or a unit would.

 The package's own `runCommandWithChildProcess` merges the variables it names over the caller's, so a test that used it would hand
 the command this run's home, session bus and search path.

 @module
 */

import { execFile, } from 'node:child_process';
import { readdir, } from 'node:fs/promises';

/**
 How one program ended and what it printed.
 */
export type EndedProgram = {
  /**
   The exit status, or -1 when a signal ended the program or it never started.
   */
  readonly status: number;

  /**
   What standard output held.
   */
  readonly stdout: string;

  /**
   What standard error held.
   */
  readonly stderr: string;
};

/**
 The most bytes of one stream a run keeps, which is far above what any command here prints.
 */
const MOST_BYTES_OF_A_STREAM = 4 * 1024 * 1024;

/**
 Milliseconds in one second.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Runs one program with only the variables given.

 @param file - the program

 @param args - its words

 @param cwd - the folder it runs in

 @param env - every variable it gets

 @param seconds - how long it may take before it is killed

 @returns how it ended and what it printed

 @example
 ```ts
 const ran = await runWithOnlyTheseVariables({ file: '/bin/true', args: [], cwd: '/', env: {}, seconds: 10, });
 ```
 */
export async function runWithOnlyTheseVariables({
  file,
  args,
  cwd,
  env,
  seconds,
}: {
  readonly file: string;
  readonly args: readonly string[];
  readonly cwd: string;
  readonly env: Readonly<Record<string, string>>;
  readonly seconds: number;
},): Promise<EndedProgram> {
  /* oxlint-disable promise/avoid-new -- execFile answers through a callback, the one bridge PP1 allows, and its error argument
     is the status of a program that ended with a failure, which is an answer here and not a rejection. */
  return await new Promise<EndedProgram>(function runIt(resolve,) {
    execFile(
      file,
      [...args,],
      {
        cwd,
        env,
        timeout: seconds * MILLISECONDS_PER_SECOND,
        killSignal: 'SIGKILL',
        maxBuffer: MOST_BYTES_OF_A_STREAM,
      },
      function answer(
        error,
        stdout,
        stderr,
      ) {
        /**
         The status the program ended with, which a signal or a start that failed has none of.
         */
        const status = error === null
          ? 0
          : (((typeof error.code) === 'number') ? error.code : -1);
        resolve({
          status,
          stdout: String(stdout,),
          stderr: String(stderr,),
        },);
      },
    );
  },);
  /* oxlint-enable promise/avoid-new */
}

/**
 Every path under a folder, from that folder, sorted, which is what a command left behind.

 @param folder - the folder

 @returns each entry's path, folders among them

 @example
 ```ts
 const left = await entriesUnder('/scratch/readings',);
 ```
 */
export async function entriesUnder(folder: string,): Promise<readonly string[]> {
  return (await readdir(
    folder,
    { recursive: true, },
  )).toSorted();
}
