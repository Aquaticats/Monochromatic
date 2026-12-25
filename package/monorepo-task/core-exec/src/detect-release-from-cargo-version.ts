#!/usr/bin/env node

/**
 The "Detect version bump" step of a release workflow for one Cargo package: reads the `[package]` version of its
 manifest, compares it with the version before a push, and publishes the outputs every release job reads.
 `.github/workflows/ide-release.yml` runs it; `release-decision.ts` holds the rules.

 Reads `MANIFEST` (the manifest's path from the repository root), `TAG_PREFIX` (what the version's tag starts with),
 `BEFORE_SHA` (the push event's `before`, empty on a dispatch), `EVENT_NAME`, `REF`, `INPUT_DRY_RUN` (the dispatch
 input, empty on a push) and `REPO_URL`; appends `should_build`, `dry_run`, `version`, `tag` and `tag_exists` to
 `GITHUB_OUTPUT`.

 A tag listing that fails reads as "no such tag", as the shell step it replaced read it; the release job asks again
 right before it creates the release.

 Imports only `node:` modules and sibling files that do, because the workflow runs it right after checkout, before any
 dependency is installed, on the runner's own Node.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/detect-release-from-cargo-version.ts
 ```
 */

import { readFile, } from 'node:fs/promises';

import {
  appendToRunnerFile,
  failWith,
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  runStep,
  say,
  StepExitError,
  withoutTrailingLineBreaks,
} from './github-actions-step-support.ts';
import { highestVersion, } from './highest-version-by-sort.ts';
import { packageVersion, } from './music-player-release-version-rules.ts';
import {
  decideReleaseRun,
  isPlainVersion,
  isRefusedDispatch,
} from './release-decision.ts';

/**
 The program name every Git command of this step runs.
 */
const GIT = 'git';

/**
 The length of a SHA-1 commit id in hexadecimal.
 */
const COMMIT_ID_LENGTH = 40;

/**
 The commit id GitHub reports as `before` when a push creates a ref: all zeros.
 */
const ZERO_COMMIT = '0'.repeat(COMMIT_ID_LENGTH,);

/**
 Reads the manifest from the checkout and returns its package version.

 @param manifest - Manifest path from the repository root

 @returns The version text, empty when the manifest declares none

 @throws {@link StepExitError} With status 1 and a message naming the file when it cannot be read

 @example
 ```ts
 const after = await readManifestVersion('package/ide/app/Cargo.toml',);
 ```
 */
async function readManifestVersion(manifest: string,): Promise<string> {
  try {
    return packageVersion(await readFile(
      manifest,
      'utf8',
    ),);
  }
  catch (error) {
    return failWith({
      message: `::error::${manifest} could not be read from ${process.cwd()} (${String(error,)}). Run this step from the repository root after the checkout step, and name the manifest in the step's MANIFEST variable.`,
      status: 1,
    },);
  }
}

/**
 Reads the version the manifest held at the commit before a push, fetching that commit when the shallow checkout lacks
 it.

 @param beforeSha - The event's `before` commit, empty when the event carries none

 @param repositoryUrl - Repository URL the commit is fetched from

 @param manifest - Manifest path from the repository root

 @returns The earlier version text, or the empty string when there is no earlier manifest

 @throws {@link StepExitError} With the fetch's or the show's own status when either fails

 @example
 ```ts
 const before = await readVersionBeforePush({ beforeSha, repositoryUrl, manifest, },);
 ```
 */
async function readVersionBeforePush(
  {
    beforeSha,
    repositoryUrl,
    manifest,
  }: {
    readonly beforeSha: string;
    readonly repositoryUrl: string;
    readonly manifest: string;
  },
): Promise<string> {
  if ((beforeSha === '') || (beforeSha === ZERO_COMMIT))
    return '';
  // A push can carry several generations, such as a merge whose second parent holds commits that were not on origin
  // yet, so the pre-push head can lie outside the depth-2 checkout. Fetch it instead of reading its absence as a
  // version bump; a failed fetch fails this job, so nothing is released.
  /**
   Whether the checkout already holds the commit, which `git cat-file -e` answers with its status.
   */
  const commitPresent = await runProgram({
    file: GIT,
    args: [
      'cat-file',
      '-e',
      `${beforeSha}^{commit}`,
    ],
    cwd: process.cwd(),
    discardStderr: true,
  },);
  if (commitPresent.status !== 0) {
    await runProgramOrEnd({
      file: GIT,
      args: [
        'fetch',
        '--no-tags',
        '--depth=1',
        repositoryUrl,
        beforeSha,
      ],
      cwd: process.cwd(),
    },);
  }
  /**
   Whether that commit holds the manifest, which `git cat-file -e` answers with its status.
   */
  const manifestPresent = await runProgram({
    file: GIT,
    args: [
      'cat-file',
      '-e',
      `${beforeSha}:${manifest}`,
    ],
    cwd: process.cwd(),
    discardStderr: true,
  },);
  if (manifestPresent.status !== 0)
    return '';
  /**
   The manifest text the commit held.
   */
  const shown = await runProgram({
    file: GIT,
    args: [
      'show',
      `${beforeSha}:${manifest}`,
    ],
    cwd: process.cwd(),
    captureStdout: true,
  },);
  if (shown.status !== 0)
    throw new StepExitError(shown.status,);
  return packageVersion(shown.stdout,);
}

/**
 Ends the step unless the version may be released: plain, and newer than a plain version before the push.

 @param before - Version before the push, empty when there was none

 @param after - Version the manifest holds now

 @param manifest - Manifest path, which the error names

 @throws {@link StepExitError} With status 1 and the error line naming the versions

 @example
 ```ts
 await checkVersionMayBeReleased({ before: '0.1.0', after: '0.2.0', manifest: 'package/ide/app/Cargo.toml', },);
 ```
 */
async function checkVersionMayBeReleased(
  {
    before,
    after,
    manifest,
  }: {
    readonly before: string;
    readonly after: string;
    readonly manifest: string;
  },
): Promise<void> {
  if (!isPlainVersion(after,)) {
    say(`::error::Version '${after}' in ${manifest} must be plain MAJOR.MINOR.PATCH.`,);
    throw new StepExitError(1,);
  }
  if ((before === '') || (before === after)
    || (!isPlainVersion(before,)))
    return;
  if (await highestVersion([
    before,
    after,
  ],) !== after) {
    say(`::error::Version went from '${before}' to '${after}'; it must increase.`,);
    throw new StepExitError(1,);
  }
}

/**
 Runs the detect step: reads the versions, decides whether this run releases, and publishes the outputs.

 @throws {@link StepExitError} When a release rule fails or a Git command ends with a status

 @example
 ```ts
 await detect();
 ```
 */
async function detect(): Promise<void> {
  /**
   The manifest whose package version is the product's version.
   */
  const manifest = requiredEnvironment('MANIFEST',);
  /**
   Repository URL a missing commit is fetched from and the tag list is read from.
   */
  const repositoryUrl = requiredEnvironment('REPO_URL',);
  /**
   What the event says about this run.
   */
  const run = {
    eventName: requiredEnvironment('EVENT_NAME',),
    ref: requiredEnvironment('REF',),
    inputDryRun: process.env
      .INPUT_DRY_RUN
      ?? '',
  };
  /**
   Version the manifest holds now.
   */
  const after = await readManifestVersion(manifest,);
  /**
   Version the commit before a push held, empty when there was none.
   */
  const before = await readVersionBeforePush({
    beforeSha: process.env
      .BEFORE_SHA
      ?? '',
    repositoryUrl,
    manifest,
  },);
  say(`before=${before}`,);
  say(`after=${after}`,);
  await checkVersionMayBeReleased({
    before,
    after,
    manifest,
  },);

  /**
   The tag this version publishes under.
   */
  const tag = `${requiredEnvironment('TAG_PREFIX',)}${after}`;
  /**
   What the tag listing printed.
   */
  const listed = await runProgram({
    file: GIT,
    args: [
      'ls-remote',
      '--tags',
      repositoryUrl,
      `refs/tags/${tag}`,
    ],
    cwd: process.cwd(),
    captureStdout: true,
  },);
  /**
   Whether that tag already stands in the repository.
   */
  const tagExists = withoutTrailingLineBreaks(listed.stdout,) !== '';

  if (isRefusedDispatch(run,)) {
    say(`::error::A real release runs only from main; this run is on ${run.ref}. Dispatch with dry-run true.`,);
    throw new StepExitError(1,);
  }
  /**
   Whether this run is a dry run and whether it builds.
   */
  const {
    dryRun,
    shouldBuild,
    tagSkipsRelease,
  } = decideReleaseRun({
    ...run,
    versionChanged: before !== after,
    tagExists,
  },);
  if (tagSkipsRelease) {
    say(`::notice::Tag ${tag} already exists; skipping the release. Releases are immutable, so it is never overwritten.`,);
  }

  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: [
      `should_build=${String(shouldBuild,)}`,
      `dry_run=${String(dryRun,)}`,
      `version=${after}`,
      `tag=${tag}`,
      `tag_exists=${String(tagExists,)}`,
      '',
    ].join('\n',),
  },);
  say(`should_build=${String(shouldBuild,)} dry_run=${String(dryRun,)} tag=${tag} tag_exists=${String(tagExists,)}`,);
}

await runStep(detect,);
