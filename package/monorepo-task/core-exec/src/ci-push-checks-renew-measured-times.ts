#!/usr/bin/env node

/**
 Renews every committed list of measured times the push checks divide work by, from the newest finished whole runs of
 `main` on GitHub.

 It reads at most three newest completed scheduled runs of `main` (the runs that start the whole Linux profile over the
 whole tree), parses the time lines their jobs already print, and writes a data file only when a number moved by more
 than the spread among those runs. No red package, crate, suite or task time is used. A number no run measured keeps
 its committed value, and a package or file no longer in the tree keeps its entry.

 Run from the checkout root. With `--dry-run`, prints what it would write and writes nothing.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/ci-push-checks-renew-measured-times.ts --dry-run
 ```
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  renewMeasuredTimes,
} from './ci-push-checks-measured-times-renewal.ts';
import {
  say,
} from './github-actions-step-support.ts';
import {
  runProgram,
} from './github-actions-step-support-program.ts';

/**
 Runs `gh` in the checkout and returns what it answered.

 @param request - arguments and standard input

 @param cwd - the checkout root

 @returns exit status and captured streams

 @example
 ```ts
 await ghProgram({ args: ['--version',], stdin: '', cwd: process.cwd() });
 ```
 */
async function ghProgram({
  args,
  stdin,
}: {
  readonly args: readonly string[];
  readonly stdin: string;
},): Promise<{
  readonly exitCode: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  /**
   What the program left.
   */
  const result = await runProgram({
    file: 'gh',
    args,
    input: stdin,
    cwd: process.cwd(),
    captureStdout: true,
    captureStderr: true,
    reportStartFailure: false,
  },);
  return {
    exitCode: result.status,
    stdout: result.stdout,
    stderr: result.stderr,
  };
}

/**
 The command's entry.

 @returns nothing

 @throws Error when GitHub cannot be read or a data file is missing or malformed
 */
async function main(): Promise<void> {
  /**
   Whether the run writes no file.
   */
  const dryRun = process.argv.includes('--dry-run',);
  /**
   The checkout root.
   */
  const cwd = process.cwd();
  /**
   What the renewal read and decided.
   */
  const renewal = await renewMeasuredTimes({
    readText: async function readDataFile(path: string,): Promise<string> {
      return await readFile(
        join(
          cwd,
          path,
        ),
        'utf8',
      );
    },
    runGh: ghProgram,
  },);
  for (const line of renewal.logLines) say(line,);
  for (const file of renewal.files) {
    if (dryRun) {
      say(`measured times: dry run would write ${file.path}`,);
      continue;
    }
    await writeFile(
      join(
        cwd,
        file.path,
      ),
      file.newText,
      'utf8',
    );
    say(`measured times: wrote ${file.path}`,);
  }
}

if (import.meta.main) await main();
