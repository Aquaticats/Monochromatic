#!/usr/bin/env node

/**
 The "Check the shared libraries and the glibc floor" step of a release build: the libraries and the newest glibc symbol
 version are what the archive's install notes promise, so a new library or a newer symbol fails the run until the notes,
 the README and the workflow are updated together.

 Reads `PROGRAM`, `ARCH` (for the messages), `EXPECTED_NEEDED` (the exact sorted library names separated by single
 spaces) and `GLIBC_FLOOR` (the newest version the executable may need). `file`, `objdump` and `sort` run as they did in
 the shell step.

 It imports `elf-needs-from-objdump.ts`, whose import Node before 24 cannot parse, so run it after the step that installs
 the pinned Node.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/check-shared-libraries-and-glibc-floor.ts
 ```
 */

import {
  glibcVersions,
  neededLibraries,
} from './elf-needs-from-objdump.ts';
import {
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';
import { highestVersion, } from './highest-version-by-sort.ts';

/**
 Returns what `objdump` reports about the program.

 @param report - The option that picks the report

 @param program - Path of the executable

 @returns The report

 @throws {@link StepExitError} With `objdump`'s status when it fails

 @example
 ```ts
 const headers = await objdumpReport({ report: '--private-headers', program: 'a.out', },);
 ```
 */
async function objdumpReport(
  {
    report,
    program,
  }: {
    readonly report: string;
    readonly program: string;
  },
): Promise<string> {
  /**
   What objdump printed.
   */
  const printed = await runProgram({
    file: 'objdump',
    args: [
      report,
      program,
    ],
    captureStdout: true,
    cwd: process.cwd(),
  },);
  if (printed.status !== 0)
    throw new StepExitError(printed.status,);
  return printed.stdout;
}

await runStep(async function checkSharedLibrariesAndGlibcFloor(): Promise<void> {
  /**
   The executable that ships.
   */
  const program = requiredEnvironment('PROGRAM',);
  /**
   The architecture the messages name.
   */
  const arch = requiredEnvironment('ARCH',);
  await runProgramOrEnd({
    file: 'file',
    args: [program,],
    cwd: process.cwd(),
  },);
  /**
   The library names, each followed by a space, as `tr '\n' ' '` leaves them.
   */
  const needed = neededLibraries(await objdumpReport({
    report: '--private-headers',
    program,
  },),)
    .map(function spaced(name: string,): string {
      return `${name} `;
    },)
    .join('',);
  say(`needed: ${needed}`,);
  /**
   The list the install notes promise, with the same trailing space.
   */
  const expected = `${requiredEnvironment('EXPECTED_NEEDED',)} `;
  if (needed !== expected) {
    say(`::error::The ${arch} executable needs '${needed}', INSTALL.txt names '${expected}'.`,);
    throw new StepExitError(1,);
  }
  /**
   The glibc versions the executable's symbols name.
   */
  const versions = glibcVersions(await objdumpReport({
    report: '--dynamic-syms',
    program,
  },),);
  if (versions.length === 0) {
    say(`::error::objdump names no glibc symbol version in ${program}, so its glibc floor cannot be checked.`,);
    throw new StepExitError(1,);
  }
  /**
   The newest glibc version the executable needs.
   */
  const needs = await highestVersion(versions,);
  say(`newest glibc symbol version: ${needs}`,);
  /**
   The newest version the install notes promise is enough.
   */
  const floor = requiredEnvironment('GLIBC_FLOOR',);
  if (await highestVersion([
    needs,
    floor,
  ],) !== floor) {
    say(`::error::The ${arch} executable needs glibc ${needs}, INSTALL.txt names ${floor}.`,);
    throw new StepExitError(1,);
  }
},);
