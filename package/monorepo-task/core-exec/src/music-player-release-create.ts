/**
 The "Create the GitHub pre-release with all assets" step of the `release` job of
 `.github/workflows/music-player-release.yml`: the one place a release is created. A dry run prints the command instead of
 running it.

 Releases of this repository are immutable, so every file is attached in the one call that creates the release, and a
 real run refuses a ref other than `main` and leaves a tag that appeared since the detect job alone.

 Imports only `node:` modules and sibling files that do, because the workflow runs it before any dependency is
 installed.

 @module
 */

import { readdir, } from 'node:fs/promises';

import { bashQuotedWord, } from './bash-quoted-word.ts';
import {
  failWith,
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  say,
} from './github-actions-step-support.ts';
import { NOTES_FILE, } from './music-player-release-notes.ts';

/**
 The one ref a real release is made from.
 */
const MAIN_REF = 'refs/heads/main';

/**
 What the run does: prints the command, or runs it.

 @returns True for a dry run

 @throws {@link StepExitError} With status 1 when `DRY_RUN` is neither `true` nor `false`, so an unexpected value never
 creates a release

 @example
 ```ts
 const dryRun = isDryRun();
 ```
 */
function isDryRun(): boolean {
  /**
   What the detect job decided.
   */
  const value = requiredEnvironment('DRY_RUN',);
  if ((value !== 'true') && (value !== 'false')) {
    failWith({
      message: `::error::DRY_RUN is "${value}", not true or false. Releases are immutable, so nothing is created until the detect job's decision can be read.`,
      status: 1,
    },);
  }
  return value === 'true';
}

/**
 The release files to attach: everything in the assets folder but hidden files, in byte order, as `assets/*` expands.

 @param assets - Folder the release files were downloaded into

 @returns Each file's path

 @example
 ```ts
 const files = await filesToAttach('assets',);
 ```
 */
async function filesToAttach(assets: string,): Promise<readonly string[]> {
  return (await readdir(assets,))
    .filter(function isShown(name: string,): boolean {
      return !name.startsWith('.',);
    },)
    .toSorted()
    .map(function pathOf(name: string,): string {
      return `${assets}/${name}`;
    },);
}

/**
 Runs the whole step.

 @throws {@link StepExitError} With status 1 when a real release is asked for outside `main`, or with the status of the
 failing command

 @example
 ```ts
 await createRelease();
 ```
 */
export async function createRelease(): Promise<void> {
  /**
   Whether to print the command instead of running it.
   */
  const dryRun = isDryRun();
  /**
   Tag of the release.
   */
  const tag = requiredEnvironment('TAG',);
  /**
   `owner/name` of the repository.
   */
  const repository = requiredEnvironment('REPO',);
  /**
   Folder the release files were downloaded into.
   */
  const assets = process.env
    .ASSETS
    ?? 'assets';
  await runProgramOrEnd({
    file: 'ls',
    args: [
      '-l',
      '--all',
      `${assets}/`,
    ],
    cwd: process.cwd(),
  },);
  if (!dryRun) {
    /**
     The ref the run is on.
     */
    const ref = requiredEnvironment('REF',);
    if (ref !== MAIN_REF) {
      failWith({
        message: `::error::A real release runs only from main, not ${ref}.`,
        status: 1,
      },);
    }
    /**
     Whether the tag exists by now: a tag created since the detect job must not be touched.
     */
    const lookup = await runProgram({
      file: 'gh',
      args: [
        'api',
        `repos/${repository}/git/ref/tags/${tag}`,
      ],
      captureStdout: true,
      discardStderr: true,
      cwd: process.cwd(),
    },);
    if (lookup.status === 0) {
      say(`::notice::Tag ${tag} exists now; leaving it alone.`,);
      return;
    }
  }
  say(`tag: ${tag}`,);
  say('assets:',);
  await runProgramOrEnd({
    file: 'ls',
    args: [
      '-1',
      assets,
    ],
    cwd: process.cwd(),
  },);
  /**
   The `gh` call that creates the release.
   */
  const args = [
    'release',
    'create',
    tag,
    ...(await filesToAttach(assets,)),
    '--repo',
    repository,
    '--title',
    `Music Player ${requiredEnvironment('VERSION',)} (pre-release)`,
    '--notes-file',
    NOTES_FILE,
    '--target',
    requiredEnvironment('SHA',),
    '--prerelease',
  ];
  if (dryRun) {
    say(`DRY RUN, would run: gh${args.map(function quoted(arg: string,): string {
      return ` ${bashQuotedWord(arg,)}`;
    },)
      .join('',)}`,);
    return;
  }
  await runProgramOrEnd({
    file: 'gh',
    args,
    cwd: process.cwd(),
  },);
}
