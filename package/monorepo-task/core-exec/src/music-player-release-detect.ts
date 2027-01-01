#!/usr/bin/env node

/**
 The "Detect version bump" step of `.github/workflows/music-player-release.yml`: reads the product version of the desktop
 and Android manifests, compares it with the version before a push, and publishes the outputs every release job reads.

 The rules are the workflow's own, moved out of the workflow's bash step so the workflow shell rules read one command:
 one version for the product, plain `MAJOR.MINOR.PATCH` with minor and patch at most 99 so the Android versionCode
 (`major * 10000 + minor * 100 + patch`) is unique and never decreases; a real release runs only on `main`, and
 everything else is a dry run whatever the dispatch input says; a push builds only when the version changed, and an
 existing tag skips a release instead of failing it; a real release needs the changelog file of its version to hold some
 text.

 Imports only `node:` modules and sibling files that do, because the workflow runs it right after checkout, before any
 dependency is installed.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/music-player-release-detect.ts
 ```
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  appendToRunnerFile,
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';
import { packageVersion, } from './cargo-package-version.ts';
import {
  ANDROID_MANIFEST,
  checkVersionRules,
  DESKTOP_MANIFEST,
  hasNonWhitespace,
  isAlphaProductVersion,
  versionCode,
} from './music-player-release-version-rules.ts';

//region Constants

/**
 The folder of the changelog files, named `<version>.md`, which a real release requires.
 */
const CHANGELOG_FOLDER = 'package/music-player/changelog';

/**
 The ref a real release runs on; any other ref is a dry run.
 */
const MAIN_REF = 'refs/heads/main';

/**
 The zero commit GitHub reports as `before` when a push creates a ref.
 */
const ZERO_COMMIT = '0000000000000000000000000000000000000000';

/**
 The tag prefix of a music player release.
 */
const TAG_PREFIX = 'music-player-v';

/**
 The program name every Git command of this step runs.
 */
const GIT = 'git';

/**
 The lines the step logs for each piece of work an alpha leaves out, so no step disappears without a word.
 */
const ALPHA_OMISSIONS: readonly string[] = [
  'no proof job: an alpha waits for no push check.',
  'no desktop end-to-end checks: an alpha runs no test suite.',
  'no speed checks: an alpha waits for no speed comparison.',
  "no trial of the public files: an alpha's downloads are not tried after it is out.",
  'no Windows tests: an alpha runs no test suite.',
  'no macOS tests: an alpha runs no test suite.',
  'no Alpine tests: an alpha runs no test suite.',
  'no Alpine smoke tests: an alpha runs no test suite.',
  'no Flatpak tests: an alpha runs no test suite.',
  'no Flatpak start check: an alpha runs no test suite.',
  'no desktop binary smoke tests: an alpha runs no test suite.',
  'no Flatpak repository publish: an alpha does not go into the Flatpak repository.',
];

//endregion Constants

//region Reading the manifests and the earlier version

/**
 Reads one manifest from the checkout and returns its product version.

 @param path - Manifest path relative to the checkout

 @returns The version text

 @throws {@link StepExitError} With status 1 and a message naming the file when it cannot be read

 @example
 ```ts
 const after = await readManifestVersion(DESKTOP_MANIFEST,);
 ```
 */
async function readManifestVersion(path: string,): Promise<string> {
  try {
    return packageVersion(await readFile(
      path,
      'utf8',
    ),);
  }
  catch (error) {
    say(
      `::error::${path} could not be read from ${process.cwd()} (${String(error,)}). Run this step from the repository root after the checkout step, so that the manifest exists beside it.`,
    );
    throw new StepExitError(1,);
  }
}

/**
 Reads the version the desktop manifest held at the commit before a push, fetching that commit when the shallow
 checkout lacks it.

 @param beforeSha - The event's `before` commit, empty when the event carries none

 @param repositoryUrl - Repository URL the commit is fetched from

 @returns The earlier version text, or the empty string when there is no earlier manifest

 @throws {@link StepExitError} With the fetch's or the show's own status when either fails

 @example
 ```ts
 const before = await readVersionBeforePush({ beforeSha, repositoryUrl, },);
 ```
 */
async function readVersionBeforePush(
  {
    beforeSha,
    repositoryUrl,
  }: {
    readonly beforeSha: string;
    readonly repositoryUrl: string;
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
   Whether that commit holds the desktop manifest, which `git cat-file -e` answers with its status.
   */
  const manifestPresent = await runProgram({
    file: GIT,
    args: [
      'cat-file',
      '-e',
      `${beforeSha}:${DESKTOP_MANIFEST}`,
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
      `${beforeSha}:${DESKTOP_MANIFEST}`,
    ],
    cwd: process.cwd(),
    captureStdout: true,
  },);
  if (shown.status !== 0)
    throw new StepExitError(shown.status,);
  return packageVersion(shown.stdout,);
}

//endregion Reading the manifests and the earlier version

//region The checks and the decision

/**
 Says whether the tag of this version already stands in the repository.

 @param repositoryUrl - Repository URL the tag list is read from

 @param tag - Tag to look for

 @returns Whether `git ls-remote --tags` printed it

 @throws {@link StepExitError} With Git's own status when the tags could not be listed

 @example
 ```ts
 const exists = await tagAlreadyExists({ repositoryUrl, tag, },);
 ```
 */
async function tagAlreadyExists(
  {
    repositoryUrl,
    tag,
  }: {
    readonly repositoryUrl: string;
    readonly tag: string;
  },
): Promise<boolean> {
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
  // A listing that failed prints nothing. Read as "no such tag", it would let every platform be built for a release that
  // already exists.
  if (listed.status !== 0) {
    say(
      `::error::The tags of ${repositoryUrl} could not be listed, so nobody knows whether ${tag} is released already. Run this again when the repository can be reached.`,
    );
    throw new StepExitError(listed.status,);
  }
  return listed.stdout
    .trimEnd()
    !== '';
}

/**
 Reads file text, answering the empty string for a file nobody has written yet.

 @param path - File to read

 @returns The file's text, or the empty string when there is no such file

 @example
 ```ts
 const text = await readTextOrEmpty(changes,);
 ```
 */
async function readTextOrEmpty(path: string,): Promise<string> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    // Read by its properties, not with `Error.isError`: the detect job runs on the runner's own Node, and Node 22 has no
    // such function.
    if (!(((typeof error) === 'object') && (error !== null)
      && ('code' in error)
      && (error.code === 'ENOENT')
      && ('message' in error)))
      throw error;
    say(`${path} does not exist: ${String(error.message,)}`,);
    return '';
  }
}

/**
 Fails a real release when the changelog file of its version holds no text.

 @param after - Version whose changelog file is required

 @param tag - Release's tag, which the error line names

 @throws {@link StepExitError} With status 1 when the file is missing or holds only whitespace

 @example
 ```ts
 await checkChangesFile({ after: '0.1.15', tag: 'music-player-v0.1.15', },);
 ```
 */
async function checkChangesFile(
  {
    after,
    tag,
  }: {
    readonly after: string;
    readonly tag: string;
  },
): Promise<void> {
  /**
   The changelog file's path, which the release notes are written in.
   */
  const changes = join(
    CHANGELOG_FOLDER,
    `${after}.md`,
  );
  /**
   The file's text, or the empty string when it cannot be read, which `grep` reported as no matching line.
   */
  const text = await readTextOrEmpty(changes,);
  if (!hasNonWhitespace(text,)) {
    say(
      `::error::Write the changes since the previous Music Player release in ${changes} before publishing ${tag}.`,
    );
    throw new StepExitError(1,);
  }
}

//endregion The checks and the decision

//region The step itself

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
   The event's `before` commit, empty when the event carries none.
   */
  const beforeSha = process.env
    .BEFORE_SHA
    ?? '';
  /**
   The event name, `push` or `workflow_dispatch`.
   */
  const eventName = requiredEnvironment('EVENT_NAME',);
  /**
   The ref the run was started from.
   */
  const ref = requiredEnvironment('REF',);
  /**
   The dispatch input `dry-run`, empty on a push.
   */
  const inputDryRun = requiredEnvironment('INPUT_DRY_RUN',);
  /**
   Repository URL a missing commit is fetched from and the tag list is read from.
   */
  const repositoryUrl = requiredEnvironment('REPO_URL',);
  /**
   Product version the desktop manifest holds now.
   */
  const after = await readManifestVersion(DESKTOP_MANIFEST,);
  /**
   Product version the Android manifest holds now.
   */
  const android = await readManifestVersion(ANDROID_MANIFEST,);
  /**
   Product version the commit before a push held, empty when there was none.
   */
  const before = await readVersionBeforePush({
    beforeSha,
    repositoryUrl,
  },);
  say(`before=${before}`,);
  say(`after=${after}`,);
  say(`android=${android}`,);

  /**
   The tag this version publishes under.
   */
  const tag = `${TAG_PREFIX}${after}`;
  /**
   Whether that tag already stands in the repository.
   */
  const tagExists = await tagAlreadyExists({
    repositoryUrl,
    tag,
  },);
  /**
   The tag the earlier version publishes under, which the one allowed decrease asks about.
   */
  const beforeTag = `${TAG_PREFIX}${before}`;
  /**
   Whether the earlier version's tag already stands in the repository.
   */
  const beforeTagExists = (before !== '') && (before !== after)
    ? await tagAlreadyExists({
      repositoryUrl,
      tag: beforeTag,
    },)
    : false;
  checkVersionRules({
    after,
    android,
    before,
    beforeTagExists,
  },);
  /**
   Whether this version is an alpha.
   */
  const alpha = isAlphaProductVersion(after,);
  if (alpha) {
    for (const line of ALPHA_OMISSIONS)
      say(line,);
  }

  // A real release runs only on main. Everything else is a dry run, whatever the input says.
  if ((ref !== MAIN_REF) && (eventName === 'workflow_dispatch')
    && (inputDryRun === 'false')) {
    say(`::error::A real release runs only from main; this run is on ${ref}. Dispatch with dry-run true.`,);
    throw new StepExitError(1,);
  }
  /**
   Whether this run releases for real rather than only proving the release.
   */
  const releasesForReal = (ref === MAIN_REF)
    && ((eventName === 'push')
      || ((eventName === 'workflow_dispatch') && (inputDryRun === 'false')));
  /**
   Whether this run only proves the release.
   */
  const dryRun = !releasesForReal;

  // The release key is read only for runs on main.
  /**
   Whether the release job may read the signing key.
   */
  const useReleaseKey = ref === MAIN_REF;
  // Only runs on main save caches; a dispatch from another branch restores main's and saves none (ci-caching.md).
  /**
   Whether this run may save caches.
   */
  const saveCache = ref === MAIN_REF;

  // A push builds only when the version changed; a dispatch always builds, and a real
  // dispatch builds only if the tag is free. An existing tag skips, it never fails.
  /**
   Whether the event and the version ask for a build, before the tag is considered.
   */
  const buildRequested = (eventName === 'workflow_dispatch')
    || ((eventName === 'push') && (before !== after));
  /**
   Whether an existing tag skips the requested build.
   */
  const tagSkipsRelease = buildRequested && (!dryRun)
    && tagExists;
  if (tagSkipsRelease) {
    say(`::notice::Tag ${tag} already exists; skipping the release. Releases are immutable, so it is never overwritten.`,);
  }
  /**
   Whether any job builds this run.
   */
  const shouldBuild = buildRequested && (!tagSkipsRelease);
  // A rehearsal may precede writing the release notes. Check a real release before the platform jobs start.
  if (shouldBuild && (!dryRun))
    await checkChangesFile({
      after,
      tag,
    },);

  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: [
      `should_build=${String(shouldBuild,)}`,
      `dry_run=${String(dryRun,)}`,
      `use_release_key=${String(useReleaseKey,)}`,
      `save_cache=${String(saveCache,)}`,
      `version=${after}`,
      `version_code=${String(versionCode(after,),)}`,
      `tag=${tag}`,
      `tag_exists=${String(tagExists,)}`,
      `alpha=${String(alpha,)}`,
      '',
    ].join('\n',),
  },);
  say(
    `should_build=${String(shouldBuild,)} dry_run=${String(dryRun,)} alpha=${String(alpha,)} tag=${tag} tag_exists=${String(tagExists,)} version_code=${String(versionCode(after,),)}`,
  );
}

if (import.meta.main)
  await runStep(detect,);

//endregion The step itself
