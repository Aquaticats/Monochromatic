/**
 Exercises the "Detect version bump" step of `.github/workflows/music-player-release.yml`, `music-player-release-detect.ts`:
 its pure version rules and what it writes to `GITHUB_OUTPUT` for the cases the workflow separates.

 `git` is the stand-in of `music-player-release-step-fixture.ts`, so no test here claims what real Git prints; what it
 checks is which Git commands the step runs and what it decides from their answers, and that every refusal names the
 input and the repair.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { join, } from 'node:path';

import {
  createReleaseStepFixture,
  type GitAnswers,
  type ReleaseStepRun,
} from './music-player-release-step-fixture.ts';

//region The program under test and the fixtures

/**
 The step program the workflow runs.
 */
const PROGRAM = join(import.meta.dirname, 'music-player-release-detect.ts',);

/**
 The desktop manifest, which holds the product version.
 */
const DESKTOP_MANIFEST = 'package/music-player/desktop-app/Cargo.toml';

/**
 The Android manifest, whose version must match the desktop one.
 */
const ANDROID_MANIFEST = 'package/music-player/android-app/rust/Cargo.toml';

/**
 The folder of the changelog files.
 */
const CHANGELOG_FOLDER = 'package/music-player/changelog';

/**
 The ref a real release runs on.
 */
const MAIN_REF = 'refs/heads/main';

/**
 A branch ref, where every run is a dry run.
 */
const BRANCH_REF = 'refs/heads/ci/proof-run';

/**
 The version before a push, which every push case compares against.
 */
const BEFORE_VERSION = '0.1.20';

/**
 The version after a push, which every bump case compares against.
 */
const AFTER_VERSION = '0.1.21';

/**
 The commit before a push, which the stand-in `git` holds.
 */
const BEFORE_SHA = '0123456789abcdef0123456789abcdef01234567';

/**
 The zero commit GitHub reports when a push creates a ref.
 */
const ZERO_SHA = '0000000000000000000000000000000000000000';

/**
 Repository URL the step fetches from and lists tags at.
 */
const REPOSITORY_URL = 'https://example.invalid/owner/repository';

/**
 The tag the after version publishes under.
 */
const RELEASE_TAG = `music-player-v${AFTER_VERSION}`;

/**
 The manifest text of one version, in the shape the two manifests share.

 @param version - Version the `[package]` table declares

 @returns Manifest text

 @example
 ```ts
 const text = manifestText('0.1.21',);
 ```
 */
function manifestText(version: string,): string {
  return `[package]\nname = "music-player"\nversion = "${version}"\n`;
}

/**
 Runs the detect step with the workflow's environment.

 @param options - The manifests to write, the event, what the stand-in `git` answers, and the options of the step's Node

 @returns What the step left behind

 @example
 ```ts
 const run = await runDetect({ after: '0.1.21', before: '0.1.20', },);
 ```
 */
async function runDetect(
  {
    after = AFTER_VERSION,
    android = after,
    before = BEFORE_VERSION,
    changelogText = 'Changes since the previous release.\n',
    writeChangelog = true,
    beforeSha = BEFORE_SHA,
    eventName = 'push',
    ref = MAIN_REF,
    inputDryRun = '',
    answers = {},
    nodeOptions = '',
  }: {
    readonly after?: string;
    readonly android?: string;
    readonly before?: string;
    readonly changelogText?: string;
    readonly writeChangelog?: boolean;
    readonly beforeSha?: string;
    readonly eventName?: string;
    readonly ref?: string;
    readonly inputDryRun?: string;
    readonly answers?: GitAnswers;
    readonly nodeOptions?: string;
  } = {},
): Promise<ReleaseStepRun> {
  await using fixture = await createReleaseStepFixture();
  await Promise.all([
    fixture.writeFile({ path: DESKTOP_MANIFEST, text: manifestText(after,), },),
    fixture.writeFile({ path: ANDROID_MANIFEST, text: manifestText(android,), },),
  ],);
  if (writeChangelog)
    await fixture.writeFile({ path: join(CHANGELOG_FOLDER, `${after}.md`,), text: changelogText, },);
  await fixture.answerGit({
    show: manifestText(before,),
    ...answers,
  },);
  return await fixture.run({
    program: PROGRAM,
    env: {
      BEFORE_SHA: beforeSha,
      EVENT_NAME: eventName,
      REF: ref,
      INPUT_DRY_RUN: inputDryRun,
      REPO_URL: REPOSITORY_URL,
      NODE_OPTIONS: nodeOptions,
    },
  },);
}

/**
 Node options that take `Error.isError` away before the step program loads. The detect job runs on the runner's own
 Node, and Node 22 has no such function, whatever the Node that runs this test has.
 */
const WITHOUT_ERROR_IS_ERROR = '--import=data:text/javascript,delete%20Error.isError';

//endregion The program under test and the fixtures

await describe({
  name: 'music-player-release-detect',
  children: [
    describe({
      name: 'the step',
      children: [
        it({
          name: 'builds a real release for a push on main whose version changed',
          fn: async function buildsRealRelease() {
            const run = await runDetect();
            expect(run.status,).toBe(0,);
            expect(run.outputs,).toEqual({
              should_build: 'true',
              dry_run: 'false',
              use_release_key: 'true',
              save_cache: 'true',
              version: AFTER_VERSION,
              version_code: '121',
              tag: RELEASE_TAG,
              tag_exists: 'false',
            },);
            expect(run.stdout,).toContain(`before=${BEFORE_VERSION}`,);
            expect(run.stdout,).toContain(`after=${AFTER_VERSION}`,);
            expect(run.gitCalls,).toContainEqual([
              'ls-remote',
              '--tags',
              REPOSITORY_URL,
              `refs/tags/${RELEASE_TAG}`,
            ],);
            expect(run.gitCalls.some(function isFetch(call: readonly string[],): boolean {
              return call[0] === 'fetch';
            },),).toBe(false,);
          },
        },),
        it({
          name: 'builds nothing for a push whose version did not change',
          fn: async function skipsSameVersion() {
            const run = await runDetect({
              after: BEFORE_VERSION,
              before: BEFORE_VERSION,
              writeChangelog: false,
            },);
            expect(run.status,).toBe(0,);
            expect(run.outputs.should_build,).toBe('false',);
            expect(run.outputs.dry_run,).toBe('false',);
          },
        },),
        it({
          name: 'fetches a before commit the checkout lacks, and reads no earlier version when it has no manifest',
          fn: async function fetchesMissingCommit() {
            const run = await runDetect({
              answers: { catFileCommit: 1, catFileManifest: 1, },
            },);
            expect(run.status,).toBe(0,);
            expect(run.gitCalls,).toContainEqual([
              'fetch',
              '--no-tags',
              '--depth=1',
              REPOSITORY_URL,
              BEFORE_SHA,
            ],);
            expect(run.stdout,).toContain('before=\n',);
            expect(run.outputs.should_build,).toBe('true',);
          },
        },),
        it({
          name: 'reads no earlier version for a first push whose before commit is zero',
          fn: async function firstPush() {
            const run = await runDetect({ beforeSha: ZERO_SHA, },);
            expect(run.status,).toBe(0,);
            expect(run.stdout,).toContain('before=\n',);
            expect(run.gitCalls.some(function isCatFile(call: readonly string[],): boolean {
              return call[0] === 'cat-file';
            },),).toBe(false,);
          },
        },),
        it({
          name: 'builds a dry run for a dispatch from a branch, saving no cache and reading no release key',
          fn: async function branchDispatch() {
            const run = await runDetect({
              eventName: 'workflow_dispatch',
              ref: BRANCH_REF,
              inputDryRun: 'true',
            },);
            expect(run.status,).toBe(0,);
            expect(run.outputs,).toEqual({
              should_build: 'true',
              dry_run: 'true',
              use_release_key: 'false',
              save_cache: 'false',
              version: AFTER_VERSION,
              version_code: '121',
              tag: RELEASE_TAG,
              tag_exists: 'false',
            },);
          },
        },),
        it({
          name: 'refuses a real release dispatched from a branch',
          fn: async function refusesBranchRelease() {
            const run = await runDetect({
              eventName: 'workflow_dispatch',
              ref: BRANCH_REF,
              inputDryRun: 'false',
            },);
            expect(run.status,).toBe(1,);
            expect(run.stdout,).toContain(`::error::A real release runs only from main; this run is on ${BRANCH_REF}. Dispatch with dry-run true.`,);
            expect(run.outputs,).toEqual({},);
          },
        },),
        it({
          name: 'skips a real release whose tag already exists and never fails it',
          fn: async function skipsExistingTag() {
            const run = await runDetect({
              answers: { lsRemote: `0123456789abcdef	refs/tags/${RELEASE_TAG}
`, },
            },);
            expect(run.status,).toBe(0,);
            expect(run.outputs.should_build,).toBe('false',);
            expect(run.outputs.tag_exists,).toBe('true',);
            expect(run.stdout,).toContain(`::notice::Tag ${RELEASE_TAG} already exists; skipping the release. Releases are immutable, so it is never overwritten.`,);
          },
        },),
        it({
          name: 'ends when the tags cannot be listed, because the release may exist already',
          fn: async function refusesUnknownTags() {
            const run = await runDetect({ answers: { lsRemoteStatus: 128, }, },);
            expect(run.status,).toBe(128,);
            expect(run.stdout,).toContain(`could not be listed, so nobody knows whether ${RELEASE_TAG} is released already`,);
            expect(run.outputs,).toEqual({},);
          },
        },),
        it({
          name: 'refuses a real release whose changelog nobody has written',
          fn: async function refusesMissingChangelog() {
            const run = await runDetect({ writeChangelog: false, },);
            expect(run.status,).toBe(1,);
            expect(run.stdout,).toContain(`${CHANGELOG_FOLDER}/${AFTER_VERSION}.md does not exist`,);
            expect(run.outputs,).toEqual({},);
          },
        },),
        it({
          name: 'says why a real release is refused on a Node without Error.isError, as a runner\'s Node 22 is',
          fn: async function refusesOnNodeWithoutIsError() {
            const run = await runDetect({ writeChangelog: false, nodeOptions: WITHOUT_ERROR_IS_ERROR, },);
            expect(run.stderr,).not.toContain('TypeError',);
            expect(run.status,).toBe(1,);
            expect(run.stdout,).toContain(`${CHANGELOG_FOLDER}/${AFTER_VERSION}.md does not exist`,);
          },
        },),
        it({
          name: 'refuses a real release whose changelog holds no text',
          fn: async function refusesEmptyChangelog() {
            const run = await runDetect({ changelogText: ' \n\t\n', },);
            expect(run.status,).toBe(1,);
            expect(run.stdout,).toContain(`::error::Write the changes since the previous Music Player release in ${CHANGELOG_FOLDER}/${AFTER_VERSION}.md before publishing ${RELEASE_TAG}.`,);
            expect(run.outputs,).toEqual({},);
          },
        },),
        it({
          name: 'refuses a product version that is not plain MAJOR.MINOR.PATCH',
          fn: async function refusesBadVersion() {
            const run = await runDetect({
              after: '0.1.100',
              android: '0.1.100',
              writeChangelog: false,
            },);
            expect(run.status,).toBe(1,);
            expect(run.stdout,).toContain(`::error::Version '0.1.100' in ${DESKTOP_MANIFEST} must be MAJOR.MINOR.PATCH with minor and patch at most 99.`,);
            expect(run.outputs,).toEqual({},);
          },
        },),
        it({
          name: 'refuses a version the Android manifest does not match',
          fn: async function refusesMismatch() {
            const run = await runDetect({ android: BEFORE_VERSION, },);
            expect(run.status,).toBe(1,);
            expect(run.stdout,).toContain(`::error::Version mismatch: ${DESKTOP_MANIFEST} has '${AFTER_VERSION}' but ${ANDROID_MANIFEST} has '${BEFORE_VERSION}'. Bump both.`,);
            expect(run.outputs,).toEqual({},);
          },
        },),
        it({
          name: 'refuses a version that goes down',
          fn: async function refusesDecrease() {
            const run = await runDetect({
              after: '0.1.19',
              android: '0.1.19',
              before: BEFORE_VERSION,
              writeChangelog: false,
            },);
            expect(run.status,).toBe(1,);
            expect(run.stdout,).toContain(`::error::Version went from '${BEFORE_VERSION}' to '0.1.19'; it must increase, or the Android versionCode would not.`,);
            expect(run.outputs,).toEqual({},);
          },
        },),
        it({
          name: 'fails when the earlier manifest cannot be read',
          fn: async function failsShow() {
            const run = await runDetect({ answers: { showStatus: 128, }, },);
            expect(run.status,).toBe(128,);
            expect(run.outputs,).toEqual({},);
          },
        },),
        it({
          name: 'fails when the before commit cannot be fetched',
          fn: async function failsFetch() {
            const run = await runDetect({ answers: { catFileCommit: 1, fetch: 128, }, },);
            expect(run.status,).toBe(128,);
            expect(run.outputs,).toEqual({},);
          },
        },),
      ],
    },),
  ],
},);
