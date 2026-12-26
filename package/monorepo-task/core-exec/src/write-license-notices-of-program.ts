#!/usr/bin/env node

/**
 The "Write the license notices" step of a release build: writes what the built program prints for `--licenses`, in an
 empty environment, byte for byte to the notices file, checks that the file starts with the release's version line when
 `FIRST_LINE_PREFIX` is set, compares it with the notices file the build embedded when `COMPARE_WITH` is set, and checks
 that it names the compiler of the job when `NOTICES_NAME_COMPILER` is `true`.

 Reads `PROGRAM`, `NOTICES_FILE`, optionally `FIRST_LINE_PREFIX` (what the first line must start with), optionally
 `COMPARE_WITH` (a notices file the output must equal) and optionally `NOTICES_NAME_COMPILER`. Imports only `node:` modules and sibling files that do, so it
 runs on the runner's own Node.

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
import { requireNoticesToNameTheCompiler, } from './require-notices-to-name-the-compiler.ts';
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
  /**
   What the first line must start with, or an empty string when the release does not check it.
   */
  const prefix = process.env
    .FIRST_LINE_PREFIX
    ?? '';
  if ((prefix !== '') && (!first.startsWith(prefix,))) {
    say('::error::The notices file does not start with the version line.',);
    throw new StepExitError(1,);
  }
  /**
   A notices file the program's output must equal, when the release compares them.
   */
  const expected = process.env
    .COMPARE_WITH
    ?? '';
  if (expected !== '') {
    await runProgramOrEnd({
      file: 'cmp',
      args: [
        expected,
        notices,
      ],
      cwd: process.cwd(),
    },);
  }
  if (process.env
    .NOTICES_NAME_COMPILER
    === 'true') {
    await requireNoticesToNameTheCompiler({
      notices,
      cwd: process.cwd(),
    },);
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
