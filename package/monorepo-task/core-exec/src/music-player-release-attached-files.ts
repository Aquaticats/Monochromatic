#!/usr/bin/env node

/**
 The "Check the release files" step of `.github/workflows/music-player-release.yml`: checks that the files the release
 job is about to attach are the set this run's platform plan promised, and that a real release is never a shorter one.

 `checksums` has already compared the asset set (`music-player-release-checksums.ts`). This step exists because the
 release job downloads the artifacts again, into its own workspace: what it attaches is a second read of the same
 download, and the step that creates the release is the last place a workaround or a rerun can put a file of one platform
 into a release that did not build it. A real release must also carry every platform: a dry run may prove a subset, and a
 subset that reached `main` would publish a pre-release missing the platforms a release promises
 (`doc/decision/music-player-releases.md`).

 Reads `VERSION`, `PLATFORMS` (the plan's platform names, each between two commas), `DRY_RUN`, `ASSETS` (the folder the
 artifacts were unpacked into, `assets` by default) from the environment, and prints one line per file it will attach.
 Imports only `node:` modules and sibling files that do, because the workflow runs it before any dependency is installed.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/music-player-release-attached-files.ts
 ```
 */

import { readdir, } from 'node:fs/promises';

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

//region The plan, which the release must obey

/**
 The platform names the plan published, each between two commas.

 @param text - The `plan.platforms` output, such as `,linux-x64,android,`

 @returns the platform identifiers, never empty

 @throws {@link StepExitError} With status 1 when the output names an unknown platform or no platform

 @example
 ```ts
 const ids = selectedNames(',linux-x64,',);
 ```
 */
function selectedNames(text: string,): readonly string[] {
  /**
   Every name this workflow builds, which a plan may not name another of.
   */
  const known = PLATFORMS.map(function idOf(platform: Platform,): string {
    return platform.id;
  },);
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
   The first name this workflow does not build.
   */
  const unknown = names.find(function notKnown(name: string,): boolean {
    return !known.includes(name,);
  },);
  if (unknown !== undefined) {
    failWith({
      message: `::error::The platform plan names "${unknown}", which this workflow does not build. It builds: ${known.join(', ')}. Nothing is released when the plan and this program disagree about which platforms exist.`,
      status: 1,
    },);
  }
  if (names.length === 0) {
    failWith({
      message: `::error::The platform plan names no platform, so this release would carry no file of any platform. Name one with the platforms input, or "all", and dispatch again.`,
      status: 1,
    },);
  }
  return names;
}

/**
 Refuses a real release that the plan built only part of.

 @param names - The platform names the plan built
 
 @param dryRun - Whether the run only proves the release

 @throws {@link StepExitError} With status 1 when a real release was planned for a subset

 @example
 ```ts
 refuseSubsetOfRealRelease({ names: ['android',], dryRun: false, },);
 ```
 */
function refuseSubsetOfRealRelease(
  {
    names,
    dryRun,
  }: {
    readonly names: readonly string[];
    readonly dryRun: boolean;
  },
): void {
  if (dryRun || (names.length === PLATFORMS.length))
    return;
  failWith({
    message: `::error::A real release carries every platform, and this run built ${String(names.length,)} of ${String(PLATFORMS.length,)}: ${names.join(', ')}. Releases are immutable, so a release missing a platform is only fixed by releasing a higher version; dispatch this run with dry-run true to prove a subset, or with no platforms input to release every one.`,
    status: 1,
  },);
}

//endregion The plan, which the release must obey

//region The files, which must be the plan's own

/**
 Reads the names in the assets folder.

 @param folder - Folder the artifacts were unpacked into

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
      `::error::The assets folder ${folder} could not be read (${String(error,)}). Run this step after the steps that download the asset artifacts and the checksums file, from the repository root.`,
    );
    throw new StepExitError(1,);
  }
}

//endregion The files, which must be the plan's own

//region The step

/**
 Runs the whole step: reads the plan, refuses a shortened real release, and prints what will be attached.

 @throws {@link StepExitError} With status 1 when the plan is unreadable, a real release was planned for a subset, or the
   files are not the plan's set

 @example
 ```ts
 await checkAttachedFiles();
 ```
 */
async function checkAttachedFiles(): Promise<void> {
  /**
   The product version, which every release file name carries.
   */
  const version = requiredEnvironment('VERSION',);
  /**
   The platforms this run built.
   */
  const names = selectedNames(requiredEnvironment('PLATFORMS',),);
  refuseSubsetOfRealRelease({
    names,
    dryRun: requiredEnvironment('DRY_RUN',) === 'true',
  },);
  /**
   The files the release of those platforms holds, which is what may be attached: the plan's files and the checksums
   file `checksums` wrote beside them.
   */
  const expected = [
    ...releaseFilesOf({
      platforms: platformsOf(names,),
      version,
    },),
    CHECKSUMS_RELEASE_FILE,
  ].toSorted();
  /**
   Folder the artifacts were unpacked into.
   */
  const assets = process.env
    .ASSETS
    ?? 'assets';
  /**
   The files that are there.
   */
  const actual = await namesIn(assets,);
  /**
   The files the plan promised that are not there.
   */
  const missing = expected.filter(function absent(name: string,): boolean {
    return !actual.includes(name,);
  },);
  /**
   The files that are there and this release must not carry.
   */
  const unexpected = actual.filter(function absent(name: string,): boolean {
    return !expected.includes(name,);
  },);
  if ((missing.length > 0) || (unexpected.length > 0)) {
    failWith({
      message: `::error::The files this release would attach are not the set its platform plan promised. Missing: ${missing.join(', ') || 'none'}. Unexpected: ${unexpected.join(', ') || 'none'}. Nothing is released, because a release cannot take a file afterwards.`,
      status: 1,
    },);
  }
  say(`::notice title=Release files::${String(expected.length,)} file(s) of ${String(names.length,)} platform(s): ${expected.join(', ')}`);
  if (names.length < PLATFORMS.length) {
    say(
      `::notice title=The notes name every platform::This proof run built ${names.join(', ')} of the ${String(PLATFORMS.length,)} platforms a release carries, so the release notes the next step writes name files this run holds no copy of. A real release builds every platform, and its notes are the whole list.`,
    );
  }
}

await runStep(checkAttachedFiles,);

//endregion The step
