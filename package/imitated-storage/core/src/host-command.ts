/**
 Running a command on the host.

 @packageDocumentation
 */

import { execFile, } from 'node:child_process';
import { promisify, } from 'node:util';

import { libraryPaths, } from './ldd-output.ts';

/**
 Longest one command in the guest may take.
 */
const GUEST_COMMAND_BOUND_MS = 1_200_000;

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
 Runs a host command and returns what it printed. What it wrote to standard error is passed on.

 @param command - program

 @param args - its arguments

 @returns standard output

 @example
 ```ts
 await host({ command: 'uname', args: ['-r',], },);
 ```
 */
export async function host(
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
      timeout: GUEST_COMMAND_BOUND_MS,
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
 Runs `mvm` against the local backend.

 @param args - its arguments after the backend

 @returns what it printed

 @example
 ```ts
 await mvm(['list',],);
 ```
 */
export async function mvm(args: readonly string[],): Promise<string> {
  return await host({
    command: 'mvm',
    args: [
      '--backend',
      'libvirt',
      ...args,
    ],
  },);
}

/**
 Every shared library a program loads, the C library's loader included.

 @param program - path of the program

 @returns paths of the libraries

 @example
 ```ts
 await librariesOf(process.execPath,);
 ```
 */
export async function librariesOf(program: string,): Promise<string[]> {
  return libraryPaths(await host({
    command: 'ldd',
    args: [program,],
  },),);
}
