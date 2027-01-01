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
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { runInNewContext, } from 'node:vm';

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
              version_code: '12199',
              tag: RELEASE_TAG,
              tag_exists: 'false',
              alpha: 'false',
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
              version_code: '12199',
              tag: RELEASE_TAG,
              tag_exists: 'false',
              alpha: 'false',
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
          name: 'refuses a product version that is not MAJOR.MINOR.PATCH or MAJOR.MINOR.PATCH-alpha.N',
          fn: async function refusesBadVersion() {
            const run = await runDetect({
              after: '0.1.100',
              android: '0.1.100',
              writeChangelog: false,
            },);
            expect(run.status,).toBe(1,);
            expect(run.stdout,).toContain(`::error::Version '0.1.100' in ${DESKTOP_MANIFEST} must be MAJOR.MINOR.PATCH or MAJOR.MINOR.PATCH-alpha.N with minor and patch at most 99 and N at most 98.`,);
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
    describe({
      name: 'an alpha version',
      children: [
        it({
          name: 'builds a real alpha release with alpha=true and its Android versionCode',
          fn: async function buildsAlpha() {
            const run = await runDetect({ after: '0.2.1-alpha.1', before: '0.2.0', },);
            expect(run.status,).toBe(0,);
            expect(run.outputs,).toEqual({
              should_build: 'true',
              dry_run: 'false',
              use_release_key: 'true',
              save_cache: 'true',
              version: '0.2.1-alpha.1',
              version_code: '20101',
              tag: 'music-player-v0.2.1-alpha.1',
              tag_exists: 'false',
              alpha: 'true',
            },);
            expect(run.stdout,).toContain('alpha=true',);
          },
        },),
        it({
          name: 'gives the plain version 99 after today’s number, so 0.2.1 is 20199',
          fn: async function stableCode() {
            const run = await runDetect({ after: '0.2.1', before: '0.2.0', },);
            expect(run.status,).toBe(0,);
            expect(run.outputs.version_code,).toBe('20199',);
            expect(run.outputs.alpha,).toBe('false',);
          },
        }),
        it({
          name: 'accepts the first alpha of a manifest’s version when that version has no tag',
          fn: async function firstAlphaWithoutTag() {
            const run = await runDetect({ after: '0.2.0-alpha.1', before: '0.2.0', },);
            expect(run.status,).toBe(0,);
            expect(run.outputs.version_code,).toBe('20001',);
            expect(run.outputs.alpha,).toBe('true',);
            expect(run.outputs.should_build,).toBe('true',);
          },
        },),
        it({
          name: 'refuses that alpha when the version it comes from has a tag',
          fn: async function firstAlphaTagged() {
            const run = await runDetect({
              after: '0.2.0-alpha.1',
              before: '0.2.0',
              writeChangelog: false,
              answers: {
                lsRemoteByTag: { 'refs/tags/music-player-v0.2.0': '0123456789abcdef\trefs/tags/music-player-v0.2.0\n', },
              },
            },);
            expect(run.status,).toBe(1,);
            expect(run.stdout,).toContain(`::error::Version went from '0.2.0' to '0.2.0-alpha.1'; it must increase, or the Android versionCode would not.`,);
            expect(run.outputs,).toEqual({},);
          },
        },),
        it({
          name: 'accepts an alpha above the previous release',
          fn: async function alphaAbovePrevious() {
            const run = await runDetect({ after: '0.2.0-alpha.1', before: '0.1.21', },);
            expect(run.status,).toBe(0,);
            expect(run.outputs.version_code,).toBe('20001',);
          },
        },),
        it({
          name: 'accepts the plain version above its alpha',
          fn: async function plainAboveAlpha() {
            const run = await runDetect({ after: '0.2.1', before: '0.2.1-alpha.1', },);
            expect(run.status,).toBe(0,);
            expect(run.outputs.version_code,).toBe('20199',);
          },
        },),
        it({
          name: 'refuses an alpha below the alpha before it',
          fn: async function alphaBelowAlpha() {
            const run = await runDetect({
              after: '0.2.1-alpha.1',
              before: '0.2.1-alpha.2',
              writeChangelog: false,
            },);
            expect(run.status,).toBe(1,);
            expect(run.stdout,).toContain(`::error::Version went from '0.2.1-alpha.2' to '0.2.1-alpha.1'; it must increase, or the Android versionCode would not.`,);
            expect(run.outputs,).toEqual({},);
          },
        },),
        it({
          name: 'refuses an alpha of a lower version',
          fn: async function alphaLower() {
            const run = await runDetect({
              after: '0.2.0-alpha.1',
              before: '0.2.1',
              writeChangelog: false,
            },);
            expect(run.status,).toBe(1,);
            expect(run.outputs,).toEqual({},);
          },
        },),
        it({
          name: 'refuses a version the Android manifest does not match as an alpha',
          fn: async function alphaMismatch() {
            const run = await runDetect({ after: '0.2.1-alpha.1', android: '0.2.1', writeChangelog: false, },);
            expect(run.status,).toBe(1,);
            expect(run.stdout,).toContain(`::error::Version mismatch: ${DESKTOP_MANIFEST} has '0.2.1-alpha.1' but ${ANDROID_MANIFEST} has '0.2.1'. Bump both.`,);
            expect(run.outputs,).toEqual({},);
          },
        },),
        it({
          name: 'refuses a malformed alpha version and names the repair',
          fn: async function malformedAlpha() {
            await Promise.all(['0.2.1-alpha', '0.2.1-alpha.1.2', '0.2.1-Alpha.1', '0.2.1-alpha.99', '0.2.1-alpha.01', '0.2.1-beta.1', '0.2.1-alpha.1+x',].map(async function refusesOne(version: string,) {
              const run = await runDetect({ after: version, before: '0.2.0', writeChangelog: false, },);
              expect(run.status,).toBe(1,);
              expect(run.stdout,).toContain(`::error::Version '${version}' in ${DESKTOP_MANIFEST} must be MAJOR.MINOR.PATCH or MAJOR.MINOR.PATCH-alpha.N with minor and patch at most 99 and N at most 98.`,);
              expect(run.outputs,).toEqual({},);
            },),);
          },
        },),
        it({
          name: 'requires the changelog file of a real alpha release, and accepts a short one',
          fn: async function alphaChangelog() {
            const missing = await runDetect({ after: '0.2.1-alpha.1', before: '0.2.0', writeChangelog: false, },);
            expect(missing.status,).toBe(1,);
            expect(missing.stdout,).toContain(`${CHANGELOG_FOLDER}/0.2.1-alpha.1.md does not exist`,);
            const empty = await runDetect({ after: '0.2.1-alpha.1', before: '0.2.0', changelogText: ' \n', },);
            expect(empty.status,).toBe(1,);
            const short = await runDetect({ after: '0.2.1-alpha.1', before: '0.2.0', changelogText: 'First alpha.\n', },);
            expect(short.status,).toBe(0,);
            expect(short.outputs.should_build,).toBe('true',);
          },
        },),
        it({
          name: 'says in one line each what an alpha leaves out',
          fn: async function alphaOmissions() {
            const run = await runDetect({ after: '0.2.1-alpha.1', before: '0.2.0', },);
            expect(run.status,).toBe(0,);
            for (const line of [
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
            ]) expect(run.stdout,).toContain(`${line}\n`,);
            const plain = await runDetect({ after: '0.2.1', before: '0.2.0', },);
            expect(plain.stdout,).not.toContain('no proof job:',);
          },
        },),
        it({
          name: 'skips a real alpha release whose tag already exists and never overwrites it',
          fn: async function alphaExistingTag() {
            const run = await runDetect({
              after: '0.2.1-alpha.1',
              before: '0.2.0',
              answers: { lsRemote: '0123456789abcdef\trefs/tags/music-player-v0.2.1-alpha.1\n', },
            },);
            expect(run.status,).toBe(0,);
            expect(run.outputs.should_build,).toBe('false',);
            expect(run.outputs.tag_exists,).toBe('true',);
            expect(run.stdout,).toContain('Releases are immutable, so it is never overwritten.',);
          },
        },),
        it({
          name: 'computes the same Android versionCode as app/build.gradle.kts, and versionName is the whole version',
          fn: async function androidAgrees() {
            const script = await readFile(new URL('../../../music-player/android-app/app/build.gradle.kts', import.meta.url), 'utf8',);
            expect(script,).toContain(String.raw`Regex("""(?m)^version\s*=\s*"(\d+)\.(\d+)\.(\d+)(?:-alpha\.(\d+))?"\s*$""")`);
            const formulaLine = script.split('\n',).find(function isFormula(line: string,): boolean {
              return line.startsWith('val productVersionCode: Int = ',);
            },);
            expect(formulaLine,).toBeDefined();
            const expression = (formulaLine ?? '').slice('val productVersionCode: Int = '.length,).replaceAll('?:', '??',);
            expect(script,).toContain('versionName = productVersionName',);
            expect(script,).toContain('val productVersionName: String = if (productAlphaNumber == null) productVersionCore else "$productVersionCore-alpha.$productAlphaNumber"',);
            await Promise.all(([
              ['0.2.1-alpha.1', '20101',],
              ['0.2.1', '20199',],
              ['0.1.21', '12199',],
              ['0.2.0-alpha.1', '20001',],
            ] as const).map(async function agrees([version, expected,]: readonly [string, string,]) {
              const [core = '', alphaText,] = version.split('-alpha.',);
              const [major = 0, minor = 0, patch = 0,] = core.split('.',).map(Number,);
              const productAlphaNumber = alphaText === undefined ? null : Number(alphaText,);
              const productVersionParts = [major, minor, patch,];
              const gradleCode: unknown = runInNewContext(expression, { productVersionParts, productAlphaNumber, },);
              expect(String(gradleCode,),).toBe(expected,);
              const run = await runDetect({ after: version, before: '0.1.20', },);
              expect(run.status,).toBe(0,);
              expect(run.outputs.version_code,).toBe(expected,);
            },),);
          },
        },),
      ],
    },),
  ],
},);
