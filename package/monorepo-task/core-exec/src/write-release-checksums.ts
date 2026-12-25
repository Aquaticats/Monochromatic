#!/usr/bin/env node

/**
 The "Check the asset set and write SHA256SUMS" step of a release: the files the build jobs uploaded must be exactly the
 ones named, and their checksums are written as `sha256sum` prints them.

 The arguments are the file names a release holds. Reads `ASSETS` (the folder the artifacts were unpacked into,
 `assets` by default), `CHECKSUMS` (the folder `SHA256SUMS` is written into, `checksums` by default) and
 `RUNNER_TEMP`. When one file of the release was built twice and ships once, `IDENTICAL_COPY` names the other copy,
 which must equal the file of the same name in `ASSETS`, and `IDENTICAL_COPY_MESSAGE` is what the run says when it does
 not.

 Imports only `node:` modules and sibling files that do, because the release's jobs run it on the runner's own Node.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/write-release-checksums.ts app-1.0.0-linux-x64.tar.gz notices.txt
 ```
 */

import {
  mkdir,
  mkdtemp,
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  join,
} from 'node:path';

import {
  failWith,
  requiredEnvironment,
  runProgram,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';
import { runProgramIntoFileOrEnd, } from './run-program-into-file.ts';

/**
 The checksums file's name, which release notes send readers to.
 */
const CHECKSUMS_FILE = 'SHA256SUMS';

/**
 Ends the step when the folder holds other files than the release names, after printing how the two lists differ.

 @param expected - The names the release holds, sorted

 @param folder - The folder the artifacts were unpacked into

 @throws {@link StepExitError} With status 1 when the lists differ, or when the folder cannot be read

 @example
 ```ts
 await checkAssetSet({ expected: ['a',], folder: 'assets', },);
 ```
 */
async function checkAssetSet(
  {
    expected,
    folder,
  }: {
    readonly expected: readonly string[];
    readonly folder: string;
  },
): Promise<void> {
  /**
   The names in the folder, hidden files left out, as `ls` and the release's `assets/*` leave them out.
   */
  const actual = (await readdir(folder,))
    .filter(function shown(name: string,): boolean {
      return !name.startsWith('.',);
    },)
    .toSorted();
  if (actual.join('\n',) === expected.join('\n',))
    return;
  say('::error::Unexpected asset set.',);
  /**
   Where the two lists are written for `diff`.
   */
  const work = await mkdtemp(join(
    requiredEnvironment('RUNNER_TEMP',),
    'asset-set.',
  ),);
  await writeFile(
    join(
      work,
      'expected-assets',
    ),
    `${expected.join('\n',)}\n`,
  );
  await writeFile(
    join(
      work,
      'downloaded-assets',
    ),
    `${actual.join('\n',)}\n`,
  );
  // The difference is for the reader of the log; its status only says that there is one.
  await runProgram({
    file: 'diff',
    args: [
      'expected-assets',
      'downloaded-assets',
    ],
    cwd: work,
  },);
  throw new StepExitError(1,);
}

/**
 Ends the step when the other copy of a release file differs from the one that ships.

 @param assets - The folder of the release files

 @param copy - Path of the other copy

 @throws {@link StepExitError} With status 1 and the message the workflow gives

 @example
 ```ts
 await checkIdenticalCopy({ assets: 'assets', copy: 'notices-arm64/notices.txt', },);
 ```
 */
async function checkIdenticalCopy(
  {
    assets,
    copy,
  }: {
    readonly assets: string;
    readonly copy: string;
  },
): Promise<void> {
  /**
   What `cmp` answered; it prints where the two differ.
   */
  const compared = await runProgram({
    file: 'cmp',
    args: [
      join(
        assets,
        basename(copy,),
      ),
      copy,
    ],
    cwd: process.cwd(),
  },);
  if (compared.status === 0)
    return;
  say(process.env
    .IDENTICAL_COPY_MESSAGE
    ?? `::error::${copy} differs from the file of the same name in ${assets}; the release carries one of them, so both must be the same bytes.`,);
  throw new StepExitError(1,);
}

await runStep(async function writeReleaseChecksums(): Promise<void> {
  /**
   The names the release holds, in byte order, which is the order `sha256sum -- *` listed them in.
   */
  const expected = process.argv
    .slice(2,)
    .toSorted();
  if (expected.length === 0) {
    failWith({
      message: '::error::No file name was given. Pass every file name the release holds as an argument of this step.',
      status: 1,
    },);
  }
  /**
   The folder of the release files.
   */
  const assets = process.env
    .ASSETS
    ?? 'assets';
  /**
   The folder the checksums file is written into.
   */
  const checksums = process.env
    .CHECKSUMS
    ?? 'checksums';
  await checkAssetSet({
    expected,
    folder: assets,
  },);
  /**
   The other copy of a file built twice, when the release has one.
   */
  const copy = process.env
    .IDENTICAL_COPY
    ?? '';
  if (copy !== '') {
    await checkIdenticalCopy({
      assets,
      copy,
    },);
  }
  await mkdir(
    checksums,
    { recursive: true, },
  );
  /**
   Where the checksums are written, from the folder the step runs in.
   */
  const output = join(
    checksums,
    CHECKSUMS_FILE,
  );
  await runProgramIntoFileOrEnd({
    file: 'sha256sum',
    args: [
      '--',
      ...expected,
    ],
    outputFile: output,
    cwd: assets,
  },);
  process.stdout
    .write(await readFile(
      output,
      'utf8',
    ),);
},);
