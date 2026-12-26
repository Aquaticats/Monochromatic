/**
 The "Package (Linux tarball)" step of a product's release workflow: stages the built program with its launcher entry,
 licenses, notices and install notes, and writes the archive with fixed modes, order, owner and timestamps, so the same
 inputs give the same tar stream.

 `cp`, `find`, `chmod`, `git`, `tar` and `gzip` run as they did in the shell step, so the bytes of the archive are
 theirs.

 It imports `music-player-release-action-support.ts`, which Node before 24 cannot parse, so run it after the step that
 installs the pinned Node.

 @module
 */

import {
  mkdir,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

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
 Sets every folder to 755, every file to 644 and the program to 755.

 @param stage - The staged top folder

 @param program - The staged program

 @throws {@link StepExitError} With the failing command's status

 @example
 ```ts
 await setModes({ stage: 'stage', program: 'stage/bin/monochromatic-ide', },);
 ```
 */
async function setModes(
  {
    stage,
    program,
  }: {
    readonly stage: string;
    readonly program: string;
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
  await programOrEnd({
    file: 'chmod',
    args: [
      '755',
      program,
    ],
  },);
}

/**
 Stages and packs the product's archive. Reads `VERSION`, `ARCH`, `MACHINE`, `PROGRAM` (the built executable) and
 `RUNNER_TEMP`, whose `<product.id>-assets` folder holds the notices and receives the archive.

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
   The staged program.
   */
  const program = `${stage}/bin/${product.programName}`;
  await rm(
    stageRoot,
    {
      recursive: true,
      force: true,
    },
  );
  await Promise.all([
    `${stage}/bin`,
    `${stage}/share/applications`,
  ].map(async function make(folder: string,): Promise<void> {
    await mkdir(
      folder,
      { recursive: true, },
    );
  },),);
  await programOrEnd({
    file: 'cp',
    args: [
      requiredEnvironment('PROGRAM',),
      program,
    ],
  },);
  await programOrEnd({
    file: 'cp',
    args: [
      `${product.appFolder}/share/applications/${product.desktopEntry}`,
      `${stage}/share/applications/`,
    ],
  },);
  await programOrEnd({
    file: 'cp',
    args: [
      'LICENSE',
      `${stage}/LICENSE`,
    ],
  },);
  await programOrEnd({
    file: 'cp',
    args: [
      '--recursive',
      `${product.appFolder}/LICENSES`,
      `${stage}/LICENSES`,
    ],
  },);
  await programOrEnd({
    file: 'cp',
    args: [
      join(
        assets,
        releaseNoticesName({
          product,
          version,
        },),
      ),
      `${stage}/THIRD-PARTY-LICENSES.txt`,
    ],
  },);
  await writeFile(
    `${stage}/INSTALL.txt`,
    product.installText
      .split('@MACHINE@',)
      .join(requiredEnvironment('MACHINE',),),
    'utf8',
  );
  await setModes({
    stage,
    program,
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
