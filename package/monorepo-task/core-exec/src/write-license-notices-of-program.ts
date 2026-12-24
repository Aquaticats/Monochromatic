#!/usr/bin/env node

/**
 The "Write the license notices" step of a release build: writes what the built program prints for `--licenses`, in an
 empty environment, byte for byte to the notices file, and checks that the file starts with the release's version line.

 Reads `PROGRAM`, `NOTICES_FILE` and `FIRST_LINE_PREFIX` (what the first line must start with). Imports only `node:`
 modules and sibling files that do, so it runs on the runner's own Node.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/write-license-notices-of-program.ts
 ```
 */

import {
  mkdir,
  readFile,
} from 'node:fs/promises';
import { dirname, } from 'node:path';

import {
  requiredEnvironment,
  runProgramOrEnd,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';
import { runProgramIntoFileOrEnd, } from './run-program-into-file.ts';

await runStep(async function writeLicenseNotices(): Promise<void> {
  /**
   The program that carries its notices.
   */
  const program = requiredEnvironment('PROGRAM',);
  /**
   The file the release carries.
   */
  const notices = requiredEnvironment('NOTICES_FILE',);
  await mkdir(
    dirname(notices,),
    { recursive: true, },
  );
  await runProgramIntoFileOrEnd({
    file: 'env',
    args: [
      '--ignore-environment',
      program,
      '--licenses',
    ],
    outputFile: notices,
    cwd: process.cwd(),
  },);
  /**
   The notices' first line.
   */
  const first = (await readFile(
    notices,
    'utf8',
  ))
    .split('\n',)[0]
    ?? '';
  say(first,);
  if (!first.startsWith(requiredEnvironment('FIRST_LINE_PREFIX',),)) {
    say('::error::The notices file does not start with the version line.',);
    throw new StepExitError(1,);
  }
  await runProgramOrEnd({
    file: 'wc',
    args: [
      '--bytes',
      '--lines',
      notices,
    ],
    cwd: process.cwd(),
  },);
},);
