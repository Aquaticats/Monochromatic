#!/usr/bin/env node

/**
 The "Check the asset set and write SHA256SUMS" step of `.github/workflows/music-player-release.yml`: compares the files
 the build jobs uploaded with the files this run's platform plan promised, then writes the release's checksums file.

 The comparison is what keeps a shortened run honest. A dry-run dispatch may build some platforms
 (`music-player-release-selection.ts`), so the expected set is the plan's own: the files of the platforms this run built.
 Every file the plan promised must be there, so a build job that failed or was skipped fails the run here instead of
 letting a shorter asset set pass; and no file the plan did not promise may be there, so an asset of a platform the run
 did not build cannot reach the release.

 Reads `VERSION`, `PLATFORMS` (the plan's `platforms` output: the platform names, each between two commas), `ASSETS`
 (the folder the artifacts were unpacked into, `assets` by default) and `CHECKSUMS` (the folder to write the checksums
 file into, `checksums` by default) from the environment. Imports only `node:` modules and sibling files that do, because
 the workflow runs it before any dependency is installed.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/music-player-release-checksums.ts
 ```
 */

import { createHash, } from 'node:crypto';
import {
  mkdir,
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  failWith,
  requiredEnvironment,
  runStep,
  say,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';
import {
  CHECKSUMS_RELEASE_FILE,
  PLATFORMS,
  type Platform,
  platformsOf,
  releaseFilesOf,
} from './music-player-release-platforms.ts';

//region The plan the assets are compared with

/**
 The platform names the plan output holds, each between two commas.

 @param text - The `plan.platforms` output, such as `,linux-x64,android,`

 @returns the platform identifiers

 @throws {@link StepExitError} With status 1 when the output holds a name this workflow does not build, or no name at all

 @example
 ```ts
 const ids = selectedNames(',android,',);
 ```
 */
function selectedNames(text: string,): readonly string[] {
  /**
   The names between the commas.
   */
  const names = text.split(',',)
    .map(function trimmed(name: string,): string {
      return name.trim();
    },)
    .filter(function notEmpty(name: string,): boolean {
      return name !== '';
    },);
  /**
   The names this workflow does not build.
   */
  const known = PLATFORMS.map(function idOf(platform: Platform,): string {
    return platform.id;
  },);
  /**
   The first name this workflow does not build.
   */
  const unknown = names.find(function notKnown(name: string,): boolean {
    return !known.includes(name,);
  },);
  if (unknown !== undefined) {
    failWith({
      message: `::error::The platform plan names "${unknown}", which this workflow does not build. It builds: ${known.join(', ',)}. The plan and this program disagree about which platforms exist, so nothing is checked in or released; run both from one commit.`,
      status: 1,
    },);
  }
  if (names.length === 0) {
    failWith({
      message: '::error::The platform plan names no platform, so this run has no release files to check. A run that builds nothing cannot be a release proof; dispatch it again naming a platform or "all".',
      status: 1,
    },);
  }
  return names;
}

//endregion The plan the assets are compared with

//region The comparison

/**
 Reads the names in the assets folder.

 @param folder - Folder the workflow artifacts were unpacked into

 @returns the entry names, sorted

 @throws {@link StepExitError} With status 1 when the folder cannot be read

 @example
 ```ts
 const actual = await namesIn('assets',);
 ```
 */
async function namesIn(folder: string,): Promise<readonly string[]> {
  try {
    return (await readdir(folder,)).toSorted();
  }
  catch (error) {
    sayOnStandardError(
      `::error::The assets folder ${folder} could not be read (${String(error,)}). Run this step after the steps that download the asset artifacts, from the repository root; the folder holds one file per release file of this run.`,
    );
    throw new StepExitError(1,);
  }
}

/**
 Compares the files the plan promised with the files that are there, and ends the step when they differ.

 @param expected - The names the platform plan promised
 
 @param actual - The names the assets folder holds

 @throws {@link StepExitError} With status 1, naming every file missing and every file unexpected

 @example
 ```ts
 compareAssets({ expected: ['a'], actual: ['a'], },);
 ```
 */
function compareAssets(
  {
    expected,
    actual,
  }: {
    readonly expected: readonly string[];
    readonly actual: readonly string[];
  },
): void {
  /**
   The files the plan promised that are not there: a build job that failed, was skipped, or uploaded another name.
   */
  const missing = expected.filter(function absent(name: string,): boolean {
    return !actual.includes(name,);
  },);
  /**
   The files that are there and the plan did not promise: an asset of a platform this run did not build.
   */
  const unexpected = actual.filter(function absent(name: string,): boolean {
    return !expected.includes(name,);
  },);
  if ((missing.length === 0) && (unexpected.length === 0))
    return;
  failWith({
    message: `::error::The asset set is not the set this run's platform plan promised. Missing: ${missing.join(', ') || 'none'}. Unexpected: ${unexpected.join(', ') || 'none'}. A file missing means the job of a platform this run built did not produce it; a file unexpected means a platform the plan did not select uploaded one.`,
    status: 1,
  },);
}

/**
 The SHA-256 of one file, as `sha256sum` prints it.

 @param path - File to hash

 @returns the digest in lowercase hexadecimal

 @throws {@link StepExitError} With status 1 when the file cannot be read

 @example
 ```ts
 const digest = await digestOf('assets/music-player-0.1.15-linux-x64.tar.gz',);
 ```
 */
async function digestOf(path: string,): Promise<string> {
  try {
    return createHash('sha256',)
      .update(await readFile(path,),)
      .digest('hex',);
  }
  catch (error) {
    sayOnStandardError(
      `::error::${path} could not be read to hash it (${String(error,)}). Every release file is hashed into ${CHECKSUMS_RELEASE_FILE}, so a file that cannot be read stops the run rather than leaving it out.`,
    );
    throw new StepExitError(1,);
  }
}

//endregion The comparison

//region The step

/**
 Runs the whole step: reads the plan, compares the assets, and writes the checksums file.

 @throws {@link StepExitError} With status 1 when the plan is unreadable or the asset set is not the plan's

 @example
 ```ts
 await writeChecksums();
 ```
 */
async function writeChecksums(): Promise<void> {
  /**
   The product version, which every release file name carries.
   */
  const version = requiredEnvironment('VERSION',);
  /**
   The platforms this run built, as the detect job planned them.
   */
  const platforms = platformsOf(
    selectedNames(requiredEnvironment('PLATFORMS',),),
  );
  /**
   The release files the plan promised, which is the set the assets must be.
   */
  const expected = releaseFilesOf({
    platforms,
    version,
  },);
  /**
   Folder the assets were unpacked into.
   */
  const assets = process.env
    .ASSETS
    ?? 'assets';
  /**
   Folder the checksums file is written into.
   */
  const checksums = process.env
    .CHECKSUMS
    ?? 'checksums';
  compareAssets({
    expected,
    actual: await namesIn(assets,),
  },);
  /**
   One `sha256sum` line per file, in the order the names were sorted.
   */
  const lines = await Promise.all(expected.map(async function lineOf(name: string,): Promise<string> {
    /**
     The file's digest.
     */
    const digest = await digestOf(join(
      assets,
      name,
    ),);
    return `${digest}  ${name}`;
  },),);
  /**
   The checksums file's whole text, which ends with a line break as `sha256sum` writes it.
   */
  const text = `${lines.join('\n',)}\n`;
  await mkdir(
    checksums,
    { recursive: true, },
  );
  await writeFile(
    join(
      checksums,
      CHECKSUMS_RELEASE_FILE,
    ),
    text,
    'utf8',
  );
  say(`::notice title=Checked the asset set::${String(expected.length,)} release file(s) of ${String(platforms.length,)} platform(s), written into ${join(
    checksums,
    CHECKSUMS_RELEASE_FILE,
  )}`);
  say(text.trimEnd(),);
}

await runStep(writeChecksums,);

//endregion The step
