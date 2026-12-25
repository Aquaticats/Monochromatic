/**
 Runs one program with exactly the environment it is given, and answers what it printed and how it ended, for the tests that start a
 command of this package as a user's shell or a unit would.

 The package's own `runCommandWithChildProcess` merges the variables it names over the caller's, so a test that used it would hand
 the command this run's home, session bus and search path.

 @module
 */

import { execFile, } from 'node:child_process';
import { readdir, } from 'node:fs/promises';
import { promisify, } from 'node:util';
import {
  type CommandOutput,
  outputOfACommandThatThrew,
} from '../dist/final/node/index.mjs';

/**
 Milliseconds in one second.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 The most bytes of one stream a run keeps, eight mebibytes, which is above what a listing of this machine's processes holds.
 */
const BYTES_KEPT_OF_A_STREAM = 8_388_608;

/**
 `execFile` with a promise result, typed through Node's own adapter contract, as `run-command.ts` types it
 (`doc/troubleshooting/oxlint-promisify-void-return.md`).
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs a program without a shell and waits for it to end.
 */
const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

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
},): Promise<CommandOutput> {
  try {
    /**
     What the program printed.
     */
    const done = await execFileAsync(
      file,
      [...args,],
      {
        cwd,
        env: { ...env, },
        encoding: 'utf8',
        maxBuffer: BYTES_KEPT_OF_A_STREAM,
        timeout: seconds * MILLISECONDS_PER_SECOND,
        killSignal: 'SIGKILL',
      },
    );
    return {
      status: 0,
      stdout: done.stdout,
      stderr: done.stderr,
    };
  }
  catch (caught) {
    // A program that ends with a failure is an answer here: its status and streams are what a test reads.
    return outputOfACommandThatThrew(caught,);
  }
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
  /**
   Every entry, however deep.
   */
  const entries = await readdir(
    folder,
    { recursive: true, },
  );
  return entries.toSorted();
}
