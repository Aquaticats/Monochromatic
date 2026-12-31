/**
 The "Package (Linux tarball)" step of a product's release workflow: stages the built programs with their launcher entry,
 licenses, notices and install notes, and writes the archive with fixed modes, order, owner and timestamps, so the same
 inputs give the same tar stream.

 `cp`, `git`, `tar` and `gzip` run as they did in the shell step, so the bytes of the archive are theirs.

 It imports `music-player-release-action-support.ts`, which Node before 24 cannot parse, so run it after the step that
 installs the pinned Node.

 @module
 */

import {
  mkdir,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  StepExitError,
  withoutTrailingLineBreaks,
} from './github-actions-step-support.ts';
import { runTwoProgramPipelineOrEnd, } from './music-player-release-action-support.ts';
import {
  type ReleaseProduct,
  releaseArchivePathOf,
  releaseNoticesName,
  releaseStageName,
} from './product-release-layout.ts';

/**
 Runs one command in the current folder and ends the step with its status when it fails.

 @param file - Program name

 @param args - Arguments passed without a shell

 @throws {@link StepExitError} With the program's status

 @example
 ```ts
 await programOrEnd({ file: 'cp', args: ['LICENSE', 'stage/LICENSE',], },);
 ```
 */
async function programOrEnd(
  {
    file,
    args,
  }: {
    readonly file: string;
    readonly args: readonly string[];
  },
): Promise<void> {
  await runProgramOrEnd({
    file,
    args,
    cwd: process.cwd(),
  },);
}

/**
 Reads the time of the commit, which every member of the archive carries.

 @returns Seconds since 1970, as `git log -1 --format=%ct` prints them

 @throws {@link StepExitError} With Git's status when it fails

 @example
 ```ts
 const epoch = await commitEpoch();
 ```
 */
async function commitEpoch(): Promise<string> {
  /**
   What Git printed.
   */
  const printed = await runProgram({
    file: 'git',
    args: [
      'log',
      '-1',
      '--format=%ct',
    ],
    captureStdout: true,
    cwd: process.cwd(),
  },);
  if (printed.status !== 0)
    throw new StepExitError(printed.status,);
  return withoutTrailingLineBreaks(printed.stdout,);
}

/**
 The built programs of the product: `PROGRAM` for one program, or `PROGRAM_DIR` holding each program by its name.

 @param product - The product released

 @returns Each built program's path

 @throws {@link StepExitError} With status 1 when the variable is not set

 @example
 ```ts
 const built = builtProgramPaths(IDE_RELEASE_PRODUCT,);
 ```
 */
function builtProgramPaths(product: ReleaseProduct,): readonly string[] {
  /**
   The product's program names.
   */
  const programNames = product.programs;
  if (programNames.length === 1) {
    return [requiredEnvironment('PROGRAM',),];
  }
  /**
   Folder holding the built programs of this release.
   */
  const folder = requiredEnvironment('PROGRAM_DIR',);
  return programNames
    .map(function inFolder(name: string,): string {
      return join(
        folder,
        name,
      );
    },);
}

/**
 Copies one file to a staged path, making its folders first.

 @param source - File to copy

 @param destination - Staged file path

 @throws {@link StepExitError} With the failing command's status

 @example
 ```ts
 await copyOrEnd({ source: 'LICENSE', destination: 'stage/LICENSE', });
 ```
 */
async function copyOrEnd({
  source,
  destination,
}: {
  readonly source: string;
  readonly destination: string;
}): Promise<void> {
  await mkdir(
    dirname(destination,),
    { recursive: true, },
  );
  await programOrEnd({
    file: 'cp',
    args: [
      source,
      destination,
    ],
  },);
}

/**
 Sets every folder to 755, every file to 644 and each program to 755.

 @param stage - The staged top folder

 @param programs - The staged programs

 @throws {@link StepExitError} With the failing command's status

 @example
 ```ts
 await setModes({ stage: 'stage', programs: ['stage/bin/monochromatic-ide',], },);
 ```
 */
async function setModes(
  {
    stage,
    programs,
  }: {
    readonly stage: string;
    readonly programs: readonly string[];
  },
): Promise<void> {
  await programOrEnd({
    file: 'find',
    args: [
      stage,
      '-type',
      'd',
      '-exec',
      'chmod',
      '755',
      '{}',
      '+',
    ],
  },);
  await programOrEnd({
    file: 'find',
    args: [
      stage,
      '-type',
      'f',
      '-exec',
      'chmod',
      '644',
      '{}',
      '+',
    ],
  },);
  await Promise.all(programs.map(async function chmodProgram(program: string,): Promise<void> {
    await programOrEnd({
      file: 'chmod',
      args: [
        '755',
        program,
      ],
    },);
  },),);
}

/**
 Stages and packs the product's archive. Reads `VERSION`, `ARCH`, `MACHINE`, `RUNNER_TEMP`, whose `<product.id>-assets`
 folder holds the notices and receives the archive, and `PROGRAM` (one built program) or `PROGRAM_DIR` (a folder holding
 each built program by its name).

 @param product - The product released

 @throws {@link StepExitError} With the failing command's status

 @example
 ```ts
 await packageReleaseArchive(IDE_RELEASE_PRODUCT);
 ```
 */
export async function packageReleaseArchive(product: ReleaseProduct,): Promise<void> {
  /**
   The released version.
   */
  const version = requiredEnvironment('VERSION',);
  /**
   The name of the archive's top folder.
   */
  const stageName = releaseStageName({
    product,
    version,
    arch: requiredEnvironment('ARCH',),
  },);
  /**
   The runner's temporary folder.
   */
  const temporary = requiredEnvironment('RUNNER_TEMP',);
  /**
   The folder of the release files.
   */
  const assets = join(
    temporary,
    `${product.id}-assets`,
  );
  /**
   The folder that holds the top folder.
   */
  const stageRoot = join(
    temporary,
    `${product.id}-stage`,
  );
  /**
   The top folder of the archive.
   */
  const stage = join(
    stageRoot,
    stageName,
  );
  /**
   Each staged program.
   */
  const programs = product.programs
    .map(function staged(name: string,): string {
      return join(
        stage,
        releaseArchivePathOf({
          product,
          fileName: name,
        },),
      );
    },);
  await rm(
    stageRoot,
    {
      recursive: true,
      force: true,
    },
  );
  await mkdir(
    stage,
    { recursive: true, },
  );
  /**
   Each built program's source path.
   */
  const built = builtProgramPaths(product,);
  await Promise.all(programs.map(async function copyProgram(
    destination: string,
    index: number,
  ): Promise<void> {
    await copyOrEnd({
      source: built[index] ?? '',
      destination,
    },);
  },),);
  await copyOrEnd({
    source: `${product.appFolder}/share/applications/${product.desktopEntry}`,
    destination: join(
      stage,
      releaseArchivePathOf({
        product,
        fileName: product.desktopEntry,
      },),
    ),
  },);
  if (product.archiveFiles
    .includes('./LICENSE',)) {
    await copyOrEnd({
      source: 'LICENSE',
      destination: join(
        stage,
        'LICENSE',
      ),
    },);
  }
  if (product.archiveFiles
    .includes('./README.md',)) {
    await copyOrEnd({
      source: `${product.appFolder}/README.md`,
      destination: join(
        stage,
        'README.md',
      ),
    },);
  }
  /**
   Whether the archive carries the application's license files.
   */
  const carriesLicenses = product.archiveFiles
    .some(function underLicenses(file: string,): boolean {
      return file.startsWith('./LICENSES/',);
    },);
  if (carriesLicenses) {
    await programOrEnd({
      file: 'cp',
      args: [
        '--recursive',
        `${product.appFolder}/LICENSES`,
        `${stage}/LICENSES`,
      ],
    },);
  }
  await copyOrEnd({
    source: join(
      assets,
      releaseNoticesName({
        product,
        version,
      },),
    ),
    destination: join(
      stage,
      'THIRD-PARTY-LICENSES.txt',
    ),
  },);
  await writeFile(
    join(
      stage,
      'INSTALL.txt',
    ),
    product.installText
      .split('@MACHINE@',)
      .join(requiredEnvironment('MACHINE',),),
    'utf8',
  );
  await setModes({
    stage,
    programs,
  },);
  /**
   The archive.
   */
  const archive = join(
    assets,
    `${stageName}.tar.gz`,
  );
  await runTwoProgramPipelineOrEnd({
    first: {
      file: 'tar',
      args: [
        '--sort=name',
        '--owner=0',
        '--group=0',
        '--numeric-owner',
        `--mtime=@${await commitEpoch()}`,
        '--create',
        '--file',
        '-',
        '--directory',
        stageRoot,
        stageName,
      ],
    },
    second: {
      file: 'gzip',
      args: [
        '--no-name',
        '--best',
      ],
    },
    outputFile: archive,
    cwd: process.cwd(),
  },);
  await programOrEnd({
    file: 'tar',
    args: [
      '--list',
      '--verbose',
      '--file',
      archive,
    ],
  },);
}
