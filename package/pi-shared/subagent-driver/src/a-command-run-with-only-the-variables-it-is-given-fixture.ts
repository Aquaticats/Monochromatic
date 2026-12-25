/**
 Runs one program with exactly the environment it is given, and answers what it printed and how it ended, for the tests that start a
 command of this package as a user's shell or a unit would.

 The package's own `runCommandWithChildProcess` merges the variables it names over the caller's, so a test that used it would hand
 the command this run's home, session bus and search path.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { readdir, } from 'node:fs/promises';

/**
 The status of a program a signal ended, which has none of its own.
 */
const NO_STATUS = -1;

/**
 How one program ended and what it printed.
 */
export type EndedProgram = {
  /**
   The exit status, or -1 when a signal ended the program.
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
  /**
   The program as it runs, with nothing on its input.
   */
  const child = spawn(
    file,
    [...args,],
    {
      cwd,
      env,
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
      timeout: seconds * MILLISECONDS_PER_SECOND,
      killSignal: 'SIGKILL',
    },
  );
  /**
   What standard output held, piece by piece.
   */
  const stdout: string[] = [];
  /**
   What standard error held, piece by piece.
   */
  const stderr: string[] = [];
  child.stdout
    .setEncoding('utf8',);
  child.stderr
    .setEncoding('utf8',);
  child.stdout
    .on(
      'data',
      function keepOutput(piece: string,) {
        stdout.push(piece,);
      },
    );
  child.stderr
    .on(
      'data',
      function keepError(piece: string,) {
        stderr.push(piece,);
      },
    );
  /**
   The status the program ended with, which a signal has none of.
   */
  const [status,] = (await once(
    child,
    'close',
  )) as [number | null,];
  return {
    status: status ?? NO_STATUS,
    stdout: stdout.join('',),
    stderr: stderr.join('',),
  };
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
