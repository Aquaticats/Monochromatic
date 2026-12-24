#!/usr/bin/env node

/**
 The "Create the GitHub pre-release with all assets" step of a release, the one place the release is created; a dry run
 prints the command instead of running it.

 Releases are immutable, so one `gh release create` call names every file. A real release runs only from `main`, and the
 tag is looked for once more right before: a tag made since the detect job is left alone and the step succeeds.

 Reads `DRY_RUN` (`true` prints the command, `false` runs it after the two checks, anything else is refused), `REF`,
 `REPO`, `TAG`, `SHA`, `TITLE`, `NOTES_FILE` (`notes.md` by default), `ASSETS` (`assets` by default), and the
 `GH_TOKEN` `gh` reads.

 Imports only `node:` modules and sibling files that do, because the release job runs it on the runner's own Node.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/create-github-pre-release.ts
 ```
 */

import { readdir, } from 'node:fs/promises';

import {
  failWith,
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';
import { shellWordAsPrintfQ, } from './shell-word-as-printf-q.ts';

/**
 The ref a real release runs on.
 */
const RELEASE_REF = 'refs/heads/main';

/**
 Ends a real release from another ref than `main`.

 @param ref - The ref the run was started from

 @throws {@link StepExitError} With status 1 when it is not `main`

 @example
 ```ts
 checkReleaseRef('refs/heads/main',);
 ```
 */
function checkReleaseRef(ref: string,): void {
  if (ref !== RELEASE_REF) {
    say(`::error::A real release runs only from main, not ${ref}.`,);
    throw new StepExitError(1,);
  }
}

/**
 Whether the tag already stands, asked of GitHub right before creating the release. Any failure of the question reads as
 no, as the shell step read it; `gh release create` then answers for itself.

 @param repository - Owner and repository name

 @param tag - The release's tag

 @returns Whether GitHub answered for the tag

 @example
 ```ts
 const exists = await tagExistsNow({ repository: 'owner/repository', tag: 'v1.0.0', },);
 ```
 */
async function tagExistsNow(
  {
    repository,
    tag,
  }: {
    readonly repository: string;
    readonly tag: string;
  },
): Promise<boolean> {
  /**
   What `gh` answered, its output kept out of the log.
   */
  const asked = await runProgram({
    file: 'gh',
    args: [
      'api',
      `repos/${repository}/git/ref/tags/${tag}`,
    ],
    captureStdout: true,
    discardStderr: true,
    reportStartFailure: false,
    cwd: process.cwd(),
  },);
  return asked.status === 0;
}

await runStep(async function createGithubPreRelease(): Promise<void> {
  /**
   Whether this run only proves the release.
   */
  const dryRun = requiredEnvironment('DRY_RUN',);
  // The shell step ran gh, without its two checks, for any other value; a release cannot be taken back.
  if ((dryRun !== 'true') && (dryRun !== 'false')) {
    failWith({
      message: `::error::DRY_RUN is '${dryRun}', not true or false, so nobody can tell whether this run may release. Set it in the step's env from the detect job's dry_run output.`,
      status: 1,
    },);
  }
  /**
   The release's tag.
   */
  const tag = requiredEnvironment('TAG',);
  /**
   Owner and repository name.
   */
  const repository = requiredEnvironment('REPO',);
  /**
   The folder whose files the release carries.
   */
  const assets = process.env
    .ASSETS
    ?? 'assets';
  await runProgramOrEnd({
    file: 'ls',
    args: [
      '--all',
      '--format=long',
      `${assets}/`,
    ],
    cwd: process.cwd(),
  },);
  if (dryRun === 'false') {
    checkReleaseRef(requiredEnvironment('REF',),);
    if (await tagExistsNow({
      repository,
      tag,
    },)) {
      say(`::notice::Tag ${tag} exists now; leaving it alone.`,);
      return;
    }
  }
  say(`tag: ${tag}`,);
  say('assets:',);
  await runProgramOrEnd({
    file: 'ls',
    args: [
      '--format=single-column',
      assets,
    ],
    cwd: process.cwd(),
  },);
  /**
   Every file of the release, hidden files left out, as `assets/*` leaves them out.
   */
  const files = (await readdir(assets,))
    .filter(function shown(name: string,): boolean {
      return !name.startsWith('.',);
    },)
    .toSorted()
    .map(function path(name: string,): string {
      return `${assets}/${name}`;
    },);
  if (files.length === 0) {
    failWith({
      message: `::error::${assets} holds no file, so there is nothing to release. Run this step after the downloads of the release files.`,
      status: 1,
    },);
  }
  /**
   The arguments of the one `gh` call that creates the release.
   */
  const args = [
    'release',
    'create',
    tag,
    ...files,
    '--repo',
    repository,
    '--title',
    requiredEnvironment('TITLE',),
    '--notes-file',
    process.env
      .NOTES_FILE
      ?? 'notes.md',
    '--target',
    requiredEnvironment('SHA',),
    '--prerelease',
  ];
  if (dryRun === 'true') {
    say(`DRY RUN, would run: gh${args.map(function quoted(word: string,): string {
      return ` ${shellWordAsPrintfQ(word,)}`;
    },)
      .join('',)}`,);
    return;
  }
  await runProgramOrEnd({
    file: 'gh',
    args,
    cwd: process.cwd(),
  },);
},);
