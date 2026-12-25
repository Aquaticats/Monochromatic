#!/usr/bin/env node

/**
 The daily update's step that writes the Gradle library checksum files: run from the repository root, it writes the files
 that are due on a rented machine and brings them back. Nothing is built here.

 Rationale: `doc/planning/toolchain-always-latest.md` ("Gradle library checksum files").

 @module
 */

import spawn from 'nano-spawn';

import {
  type ProgramRequest,
  writeDueGradleChecksums,
} from './daily-update-gradle-checksums.ts';

/**
 Runs one program, giving its output back or letting it go to the journal.

 @param program - the program

 @param args - its arguments

 @param cwd - its working folder

 @param shown - whether what it prints goes to the journal

 @returns what it printed, empty when that went to the journal

 @throws Error when it cannot start or exits with another status than zero

 @example
 ```ts
 await run({ program: 'git', args: ['rev-parse', 'HEAD',], cwd: '.', },);
 ```
 */
async function run({
  program,
  args,
  cwd,
  shown = false,
}: ProgramRequest,): Promise<string> {
  /**
   The finished program.
   */
  const result = await spawn(
    program,
    [...args,],
    {
      cwd,
      stdio: [
        'ignore',
        shown ? 'inherit' : 'pipe',
        'inherit',
      ],
    },
  );
  return result.stdout;
}

await writeDueGradleChecksums({
  repository: process.cwd(),
  run,
  log: function journal(message: string,): void {
    process.stdout
      .write(`${message}\n`,);
  },
},);
