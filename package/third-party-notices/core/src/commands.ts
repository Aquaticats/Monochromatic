/**
 Runs the external programs the notice generator needs and collects their output.
 
 @module
 */

import { execFile, } from 'node:child_process';
import { promisify, } from 'node:util';

import { newline, } from './format.ts';

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 `execFile` with a promise result, which never goes through a shell.
 */
const execFileAsync = promisifyExecFile(execFile,);

/* oxlint-disable eslint/no-magic-numbers -- one output cap sized for cargo-about's JSON, not an arithmetic constant. */
/**
 Largest standard output or standard error the notice generator reads from one run, twice what cargo-about's desktop JSON needs.
 */
const MAX_OUTPUT_BYTES = 256 * 1_024
  * 1_024;

/**
 Captured standard output and standard error of one command.
 */
export type CommandOutput = {
  /**
   Text the command wrote to standard output.
   */
  readonly stdout: string;
  /**
   Text the command wrote to standard error.
   */
  readonly stderr: string;
};

/**
 Runs one program without a shell and captures its output.
 
 @param command - program name or path to run
 
 @param args - arguments passed to the program
 
 @param cwd - working folder of the program
 
 @returns captured standard output and standard error
 
 @throws when the program cannot start or exits with a non-zero status
 
 @example
 ```ts
 const result = await runCommand({ command: 'rustc', args: ['--version'], cwd: '.' });
 ```
 */
export async function runCommand({
  command,
  args,
  cwd,
}: {
  readonly command: string;
  readonly args: readonly string[];
  readonly cwd: string;
}): Promise<CommandOutput> {
  try {
    /**
     Finished child process with both output streams decoded as UTF-8.
     */
    const result = await execFileAsync(
      command,
      [...args,],
      {
        cwd,
        encoding: 'utf8',
        maxBuffer: MAX_OUTPUT_BYTES,
      },
    );
    return {
      stdout: result.stdout,
      stderr: result.stderr,
    };
  }
  catch (error) {
    /**
     First line of the failure, so a missing program or a failed command reads in one line.
     */
    const detail = String(error,);
    throw new Error(
      `${command} failed: ${detail.split(newline,)[0]}`,
      { cause: error, },
    );
  }
}

/**
 Reads `rustc --print sysroot`.
 
 @param cwd - working folder for the call
 
 @returns trimmed sysroot path
 
 @example
 ```ts
 const sysroot = await rustcSysroot({ cwd: '.' });
 ```
 */
export async function rustcSysroot({ cwd, }: { readonly cwd: string; }): Promise<string> {
  /**
   Captured output of `rustc --print sysroot`.
   */
  const result = await runCommand({
    command: 'rustc',
    args: [
      '--print',
      'sysroot',
    ],
    cwd,
  },);
  return result.stdout
    .trim();
}

/**
 Reads `rustc --version`.
 
 @param cwd - working folder for the call
 
 @returns trimmed version string
 
 @example
 ```ts
 const version = await rustcVersion({ cwd: '.' });
 ```
 */
export async function rustcVersion({ cwd, }: { readonly cwd: string; }): Promise<string> {
  /**
   Captured output of `rustc --version`.
   */
  const result = await runCommand({
    command: 'rustc',
    args: ['--version',],
    cwd,
  },);
  return result.stdout
    .trim();
}
