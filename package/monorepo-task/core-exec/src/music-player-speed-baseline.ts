#!/usr/bin/env node

/**
 The step of `.github/workflows/music-player-speed.yml` that gets the last published music player for the turns job:
 the newest published release whose tag is `music-player-v` followed by a plain `MAJOR.MINOR.PATCH`,
 not an alpha and not the version this commit carries,
 its `music-player-<version>-linux-x64.tar.gz`,
 checked against that release's `SHA256SUMS`.

 It downloads the public files the way `music-player-release-public-check.ts` does,
 reuses its checksum line parser and file digest,
 and reuses its Linux x64 program check so the unpacked program also prints its own version.
 Reads `REPO` (`owner/name`), `RUNNER_TEMP` and `GH_TOKEN` (read by `gh`) from the environment,
 and writes `program`, `version` and `tag` to `GITHUB_OUTPUT`.

 @example
 ```bash
 REPO=Aquaticats/Monochromatic GH_TOKEN=... \
   node package/monorepo-task/core-exec/src/music-player-speed-baseline.ts
 ```
 */

import {
  mkdir,
  readFile,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  appendToRunnerFile,
  failWith,
  requiredEnvironment,
  runProgram,
  runStep,
  say,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';
import {
  arrivedAtHttp200,
  downloadPublicFile,
} from './music-player-release-public-http.ts';
import {
  checkLinuxX64Program,
} from './music-player-release-public-linux-program.ts';
import {
  parseChecksumLine,
  sha256File,
} from './music-player-release-public-release-checksums.ts';
import type {
  ReleaseCheckFailure,
} from './music-player-release-public-result.ts';
import {
  shortErrorText,
} from './music-player-release-public-result.ts';
import {
  CHECKSUMS_RELEASE_FILE,
} from './music-player-release-platforms.ts';
import {
  DESKTOP_MANIFEST,
  isAlphaProductVersion,
  isProductVersion,
  packageVersion,
} from './music-player-release-version-rules.ts';

/**
 The tag prefix of a music player release.
 */
const TAG_PREFIX = 'music-player-v';

/**
 How many releases `gh release list` asks for when looking for the last published player.
 */
const RELEASE_LIST_LIMIT = '200';

/**
 The folder name this step works in under `RUNNER_TEMP`.
 */
const WORK_FOLDER_NAME = 'music-player-speed-baseline';

/**
 The archive's program folder inside its top folder.
 */
const PROGRAM_FOLDER = 'bin';

/**
 The archive's program name.
 */
const PROGRAM_NAME = 'music-player';

/**
 One release as `gh release list --json` prints it.

 @example
 ```ts
 const release: PublishedRelease = { tagName: 'music-player-v0.1.21', isDraft: false, isPrerelease: false, publishedAt: '2026-12-26T00:00:00Z' };
 ```
 */
type PublishedRelease = {
  /**
   Tag of the release.
   */
  readonly tagName: string;
  /**
   Whether the release is still a draft.
   */
  readonly isDraft: boolean;
  /**
   Whether GitHub marks the release as a prerelease.
   Music player releases before 1.0 are marked prerelease while their tags still carry a plain version,
   so `chooseLastRelease` reads the tag's plain version and ignores this flag.
   */
  readonly isPrerelease: boolean;
  /**
   When the release was published, or null for an unpublished one.
   */
  readonly publishedAt: string | null;
};

/**
 The version text of a music player release tag, when the tag carries a plain `MAJOR.MINOR.PATCH`.

 @param tag - Release tag to read

 @returns The version, or undefined when the tag is another product's or not a plain version

 @example
 ```ts
 const version = plainVersionOfTag('music-player-v0.1.21'); // '0.1.21'
 ```
 */
export function plainVersionOfTag(tag: string,): string | undefined {
  if (!tag.startsWith(TAG_PREFIX,)) return undefined;
  /**
   The text after the product's tag prefix.
   */
  const version = tag.slice(TAG_PREFIX.length,);
  return (isProductVersion(version,) && !isAlphaProductVersion(version,)) ? version : undefined;
}

/**
 Picks the newest published release of the music player that is not the current commit's version.
 A release is eligible when it is not a draft and its tag carries a plain MAJOR.MINOR.PATCH version other than
 the current one; GitHub's prerelease flag is ignored because pre-1.0 music player releases are marked prerelease.

 @param releases - Releases `gh release list` printed, in any order

 @param currentVersion - Version the desktop manifest of this commit carries

 @returns The chosen release, or undefined when there is none

 @example
 ```ts
 const chosen = chooseLastRelease(releases, '0.2.0');
 ```
 */
export function chooseLastRelease(
  releases: readonly PublishedRelease[],
  currentVersion: string,
): PublishedRelease | undefined {
  /**
   Published plain-version releases other than the current version, newest first.
   */
  const candidates = releases
    .filter(function isCandidate(release: PublishedRelease,): boolean {
      if (release.isDraft) return false;
      /**
       The release's product version, when its tag is a plain music player version.
       */
      const version = plainVersionOfTag(release.tagName,);
      return (version !== undefined) && (version !== currentVersion);
    },)
    .toSorted(function newestFirst(one: PublishedRelease, other: PublishedRelease,): number {
      return (other.publishedAt ?? '').localeCompare(one.publishedAt ?? '',);
    },);
  return candidates[0];
}

/**
 What `gh release list` printed.

 @param repo - Repository in `owner/name` form

 @returns The parsed releases

 @throws {@link StepExitError} With status 1 when `gh` fails or its output is not a JSON release list
 */
async function listReleases(repo: string,): Promise<readonly PublishedRelease[]> {
  /**
   What `gh release list` left.
   */
  const run = await runProgram({
    file: 'gh',
    args: [
      'release',
      'list',
      '--repo',
      repo,
      '--limit',
      RELEASE_LIST_LIMIT,
      '--order',
      'desc',
      '--json',
      'tagName,isDraft,isPrerelease,publishedAt',
    ],
    captureStdout: true,
    captureStderr: true,
    cwd: process.cwd(),
  },);
  if (run.status !== 0) {
    failWith({
      message: `::error::gh release list --repo ${repo} exited ${String(run.status,)}: ${shortErrorText(run.stderr || run.stdout,)}. The turns job needs the repository's published releases to find the last released player.`,
      status: 1,
    },);
  }
  try {
    /**
     The parsed answer.
     */
    const parsed: unknown = JSON.parse(run.stdout,);
    if (!Array.isArray(parsed,)) throw new Error('the answer is not a JSON list',);
    return parsed as readonly PublishedRelease[];
  }
  catch (error) {
    failWith({
      message: `::error::gh release list --repo ${repo} did not print a JSON release list (${String(error,)}). Check that GH_TOKEN may read releases in ${repo} and that gh release list --json tagName,isDraft,isPrerelease,publishedAt prints a list.`,
      status: 1,
    },);
  }
}

/**
 The version the desktop manifest of this commit carries.

 @returns The version text

 @throws {@link StepExitError} With status 1 when the manifest cannot be read or has no version
 */
async function currentVersion(): Promise<string> {
  /**
   The manifest text.
   */
  let manifest: string;
  try {
    manifest = await readFile(
      DESKTOP_MANIFEST,
      'utf8',
    );
  }
  catch (error) {
    failWith({
      message: `::error::${DESKTOP_MANIFEST} could not be read from ${process.cwd()} (${String(error,)}). Run this step from the repository root after the checkout step, so that the manifest exists beside it.`,
      status: 1,
    },);
  }
  /**
   The version in the manifest's `[package]` table.
   */
  const version = packageVersion(manifest,);
  if (version === '') {
    failWith({
      message: `::error::${DESKTOP_MANIFEST} has no version = "..." line in its [package] table, so this step cannot tell which released player to leave out.`,
      status: 1,
    },);
  }
  return version;
}

/**
 Gets the last published player for the speed test, checking its archive against the release's `SHA256SUMS`.

 @throws {@link StepExitError} With status 1 when no suitable release exists or its files do not match
 */
async function getLastRelease(): Promise<void> {
  /**
   Repository in `owner/name` form.
   */
  const repo = requiredEnvironment('REPO',);
  /**
   The version this commit builds.
   */
  const current = await currentVersion();
  /**
   The repository's releases.
   */
  const releases = await listReleases(repo,);
  /**
   The release chosen for the baseline.
   */
  const chosen = chooseLastRelease(
    releases,
    current,
  );
  if (chosen === undefined) {
    failWith({
      message: `::error::No published music-player release with a plain MAJOR.MINOR.PATCH version other than this commit's ${current} was found in ${repo}. Publish a music player release first; the turns job compares this build against the last release and cannot run without one.`,
      status: 1,
    },);
  }
  /**
   The chosen release's tag.
   */
  const tag = chosen.tagName;
  /**
   The chosen release's product version.
   */
  const version = plainVersionOfTag(tag,);
  if (version === undefined) {
    failWith({
      message: `::error::${tag} has no plain music player version, though the release list said it did.`,
      status: 1,
    },);
  }
  /**
   The archive the job runs as the other player.
   */
  const archiveName = `music-player-${version}-linux-x64.tar.gz`;
  /**
   Folder this step works in.
   */
  const workDir = join(
    requiredEnvironment('RUNNER_TEMP',),
    WORK_FOLDER_NAME,
  );
  await rm(
    workDir,
    {
      recursive: true,
      force: true,
    },
  );
  await mkdir(
    workDir,
    { recursive: true, },
  );
  /**
   Folder of the downloaded release files.
   */
  const downloads = join(
    workDir,
    'downloads',
  );
  await mkdir(
    downloads,
    { recursive: true, },
  );
  /**
   Public download address of the chosen release.
   */
  const baseUrl = `https://github.com/${repo}/releases/download/${tag}`;
  /**
   Local path of the downloaded `SHA256SUMS`.
   */
  const sumsPath = join(
    downloads,
    CHECKSUMS_RELEASE_FILE,
  );
  /**
   How downloading `SHA256SUMS` ended.
   */
  const sumsAnswer = await downloadPublicFile({
    url: `${baseUrl}/${CHECKSUMS_RELEASE_FILE}`,
    output: sumsPath,
    cwd: downloads,
  },);
  if (!arrivedAtHttp200(sumsAnswer,)) {
    failWith({
      message: `::error::${CHECKSUMS_RELEASE_FILE} of ${tag} could not be downloaded from ${baseUrl}/${CHECKSUMS_RELEASE_FILE} (curl exit ${String(sumsAnswer.exitStatus,)}, HTTP ${String(sumsAnswer.httpStatus,)}): ${shortErrorText(sumsAnswer.stderr,)}. The released player cannot be trusted without its checksum list.`,
      status: 1,
    },);
  }
  /**
   Local path of the downloaded archive.
   */
  const archivePath = join(
    downloads,
    archiveName,
  );
  /**
   How downloading the archive ended.
   */
  const archiveAnswer = await downloadPublicFile({
    url: `${baseUrl}/${archiveName}`,
    output: archivePath,
    cwd: downloads,
  },);
  if (!arrivedAtHttp200(archiveAnswer,)) {
    failWith({
      message: `::error::${archiveName} of ${tag} could not be downloaded from ${baseUrl}/${archiveName} (curl exit ${String(archiveAnswer.exitStatus,)}, HTTP ${String(archiveAnswer.httpStatus,)}): ${shortErrorText(archiveAnswer.stderr,)}.`,
      status: 1,
    },);
  }
  /**
   The text of `SHA256SUMS`.
   */
  const sumsText = await readFile(
    sumsPath,
    'utf8',
  );
  /**
   The digest `SHA256SUMS` records for the archive, when it lists it.
   */
  let recorded: string | undefined;
  for (const line of sumsText.split('\n',)) {
    if (line === '') continue;
    /**
     What the line holds.
     */
    const parsed = parseChecksumLine(line,);
    if ((parsed.problem === undefined) && (parsed.name === archiveName)) {
      recorded = parsed.digest;
      break;
    }
  }
  if (recorded === undefined) {
    failWith({
      message: `::error::${CHECKSUMS_RELEASE_FILE} of ${tag} does not list ${archiveName} with a valid SHA-256. The released archive cannot be checked, so the turns job cannot use it.`,
      status: 1,
    },);
  }
  /**
   The digest of the downloaded archive.
   */
  const actual = await sha256File(archivePath,);
  if (actual !== recorded) {
    failWith({
      message: `::error::${archiveName} of ${tag} does not match ${CHECKSUMS_RELEASE_FILE}: the downloaded bytes hash to ${actual}, and ${CHECKSUMS_RELEASE_FILE} records ${recorded}. Delete the release or release the next patch version with the correct archive.`,
      status: 1,
    },);
  }
  say(`${tag}: ${archiveName} matches ${CHECKSUMS_RELEASE_FILE}`,);
  /**
   Failures the unpacking and version check collects.
   */
  const failures: ReleaseCheckFailure[] = [];
  await checkLinuxX64Program({
    version,
    downloads,
    workDir,
    failures,
  },);
  if (failures.length > 0) {
    for (const failure of failures) sayOnStandardError(`::error::${failure.message}`,);
    throw new StepExitError(1,);
  }
  /**
   Path of the unpacked program the speed test uses as its baseline.
   */
  const program = join(
    workDir,
    'linux-x64',
    `music-player-${version}-linux-x64`,
    PROGRAM_FOLDER,
    PROGRAM_NAME,
  );
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `program=${program}\nversion=${version}\ntag=${tag}\n`,
  },);
  say(`The last released player is ${tag}: ${program}`,);
}

await runStep(getLastRelease,);
