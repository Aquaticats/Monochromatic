/**
 Checks that a notices file carries the standard-library notice of the compiler a job builds the program with.

 The notices task and the build are two processes, and each finds its own Rust. When they differ, the file lists the
 licenses of a standard library that is not in the program.

 Imports only `node:` modules and sibling files that do, because the jobs run it with the runner's own Node.

 @module
 */

import { readFile, } from 'node:fs/promises';

import {
  runProgram,
  say,
  StepExitError,
} from './github-actions-step-support.ts';

/**
 What stands before the compiler's version in a notices file (`package/third-party-notices/core` writes it).
 */
const BEFORE_COMPILER = 'Compiled into the program from ';

/**
 What stands after the compiler's version in a notices file.
 */
const AFTER_COMPILER = '. This is the notice that toolchain ships';

/**
 Fails the step unless the notices name the compiler this job builds with.

 @param notices - notices file to read

 @param cwd - folder `rustc` is asked in

 @throws {@link StepExitError} With status 1 when the notices name another compiler or none, and with `rustc`'s own
 status when it cannot say its version

 @example
 ```ts
 await requireNoticesToNameTheCompiler({ notices: 'target/THIRD-PARTY-LICENSES.txt', cwd: process.cwd(), });
 ```
 */
export async function requireNoticesToNameTheCompiler({
  notices,
  cwd,
}: {
  readonly notices: string;
  readonly cwd: string;
},): Promise<void> {
  /**
   The compiler's answer in this job's environment, which the build of the program has too.
   */
  const answer = await runProgram({
    file: 'rustc',
    args: ['--version',],
    captureStdout: true,
    cwd,
  },);
  if (answer.status !== 0) throw new StepExitError(answer.status,);
  /**
   The compiler this job builds with.
   */
  const compiler = answer.stdout
    .trim();
  /**
   The line of the notices that names a compiler, or nothing when no line does.
   */
  const line = (await readFile(
    notices,
    'utf8',
  ))
    .split('\n',)
    .find(function namesCompiler(candidate: string,): boolean {
      return candidate.startsWith(BEFORE_COMPILER,);
    },);
  /**
   The compiler the notices name.
   */
  const named = line === undefined
    ? 'no compiler'
    : line.slice(BEFORE_COMPILER.length,)
      .split(AFTER_COMPILER,)[0]
      ?? '';
  if (named === compiler) {
    say(`The notices name the compiler of this job: ${compiler}`,);
    return;
  }
  say(`::error::The notices name ${named}, and this job builds the program with ${compiler}, so they list the licenses of another standard library. The notices task runs rustup's default toolchain: the step that installs the toolchain has to make it the default.`,);
  throw new StepExitError(1,);
}
