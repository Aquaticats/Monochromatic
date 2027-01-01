/**
 The archive check of the build job of `.github/workflows/cargo-publish.yml`: the archive is extracted as a consumer
 would, it must hold every file of the release, and the extracted binaries are run.

 Imports only `node:` modules and sibling files that do, because a step runs on the runner's own Node.

 @module
 */

import {
  mkdir,
  mkdtemp,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  failWith,
  isExecutable,
  pathFacts,
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  say,
  StepExitError,
} from './github-actions-step-support.ts';
import {
  type Leg,
  legFlag,
  legText,
} from './crate-release-leg.ts';
import {
  binsOf,
  isWindowsLeg,
  programName,
} from './crate-release-paths.ts';
import { gitPolicySmokeArguments, } from './crate-release-smoke.ts';
import {
  checkVersionLine,
  smokeKindOf,
} from './crate-release-smoke-run.ts';

/**
 License texts an archive of a licensed entry must hold, the two files of the LGPL-3.0-or-later grant.
 */
export const REQUIRED_LICENSES = [
  'LICENSES/LGPL-3.0-or-later.txt',
  'LICENSES/GPL-3.0-or-later.txt',
] as const;

/**
 The line the log shows for the program extracted from an archive.

 @param got - What the program printed

 @returns The line

 @example
 ```ts
 printedForExtracted({ got: 'a 1.0.0', },);
 ```
 */
function printedForExtracted({ got, }: { readonly got: string; },): readonly string[] {
  return [`extracted binary: ${got}`,];
}

/**
 Extracts the archive as a consumer would, proves it holds every file of the release, and checks the extracted program,
 so a wrong layout or a program damaged by packaging fails here and not at install time.

 @param leg - The matrix entry

 @param archivePath - Path of the archive

 @throws {@link StepExitError} With the status of the extraction or of the program, and 1 for a missing file

 @example
 ```ts
 await verifyArchive({ leg, archivePath: 'dist/a-1.0.0-x86_64-unknown-linux-gnu.tar.gz', },);
 ```
 */
export async function verifyArchive(
  {
    leg,
    archivePath,
  }: {
    readonly leg: Leg;
    readonly archivePath: string;
  },
): Promise<void> {
  /**
   Whether the archive is a `.zip`.
   */
  const windows = isWindowsLeg(leg,);
  // A relative folder on Windows, because 7z is a Windows program and does not read Git Bash's /tmp paths.
  /**
   Where the archive is extracted.
   */
  const checkFolder = windows
    ? `check-${legText({
      leg,
      key: 'target',
    },)}`
    : await mkdtemp(join(
      requiredEnvironment('RUNNER_TEMP',),
      'crate-archive-',
    ),);
  if (windows) {
    await mkdir(checkFolder,);
    /**
     The `7z` run, whose progress text is not wanted.
     */
    const extracted = await runProgram({
      file: '7z',
      args: [
        'x',
        archivePath,
        `-o${checkFolder}`,
      ],
      cwd: process.cwd(),
      captureStdout: true,
    },);
    if (extracted.status !== 0) {
      say(extracted.stdout,);
      throw new StepExitError(extracted.status,);
    }
  }
  else
    await runProgramOrEnd({
      file: 'tar',
      args: [
        '--extract',
        '--gzip',
        '--file',
        archivePath,
        '--directory',
        checkFolder,
      ],
      cwd: process.cwd(),
    },);
  /**
   The archive's own folder inside the extraction.
   */
  const folder = join(
    checkFolder,
    legText({
      leg,
      key: 'stage',
    },),
  );
  /**
   The README, which an optional one is only when the crate has it.
   */
  const readme = (!legFlag({
    leg,
    key: 'readmeOptional',
  },)) || (await pathFacts(join(
    legText({
      leg,
      key: 'directory',
    },),
    'README.md',
  ),)).isFile;
  /**
   Every binary of the release.
   */
  const bins = binsOf(leg,);
  /**
   Every file the release archive must hold.
   */
  const members = [
    ...bins.map(function programOf(bin,) {
      return programName({
        leg,
        bin,
      },);
    },),
    ...(readme ? ['README.md',] : []),
    ...(legFlag({
      leg,
      key: 'licenses',
    },) ? REQUIRED_LICENSES : []),
  ];
  for (const member of members) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- the first missing file in the list is the one reported.
    if (!(await pathFacts(join(
      folder,
      member,
    ),)).isFile)
      failWith({
        message: `::error::${archivePath} holds no ${member} in its folder ${folder}, which the release of this crate must hold.`,
        status: 1,
      },);
  }
  /**
   Every binary as extracted, below the working directory or absolute, with its name.
   */
  const extracted = bins.map(function extractedProgram(bin,) {
    return {
      bin,
      program: join(
        folder,
        programName({
          leg,
          bin,
        },),
      ),
    };
  },);
  for (const { program, } of extracted) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- the first one that cannot run is the one reported.
    if (!(await isExecutable(program,)))
      failWith({
        message: `::error::${program}, extracted from ${archivePath}, is not executable.`,
        status: 1,
      },);
  }
  if (smokeKindOf(leg,) === 'git-policy-release-smoke') {
    // The wrapper's own checks take one program, which is the first the entry names.
    for (const { program, } of extracted.slice(
      0,
      1,
    ))
      // oxlint-disable-next-line eslint/no-await-in-loop -- one program, listed above.
      await runProgramOrEnd({
        file: 'cargo',
        args: gitPolicySmokeArguments({
          binary: program,
          version: legText({
            leg,
            key: 'version',
          },),
        },),
        cwd: process.cwd(),
      },);
    return;
  }
  for (const {
    bin,
    program,
  } of extracted)
    // oxlint-disable-next-line eslint/no-await-in-loop -- each binary's lines print together, in the entry's order.
    await checkVersionLine({
      leg,
      bin,
      program,
      printed: printedForExtracted,
    },);
}
