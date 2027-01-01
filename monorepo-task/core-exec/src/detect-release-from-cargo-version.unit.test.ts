/**
 Exercises the "Detect version bump" step program of a single-package release, `detect-release-from-cargo-version.ts`,
 and its rules as built.

 `git` is the stand-in of `music-player-release-step-fixture.ts`, so no test here claims what real Git prints; what it
 checks is which Git commands the step runs and what it decides from their answers, and that every refusal names the
 versions or the ref. `sort` is the real one.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { join, } from 'node:path';

import {
  decideReleaseRun,
  isNewerVersion,
  isRefusedDispatch,
  isReleasableVersion,
  RELEASE_REF,
} from '../dist/final/node/testing-release-step-programs.mjs';
import {
  createReleaseStepFixture,
  type GitAnswers,
  type ReleaseStepRun,
} from './music-player-release-step-fixture.ts';

//region The program under test and the fixtures

/**
 The step program the workflow runs.
 */
const PROGRAM = join(
  import.meta.dirname,
  'detect-release-from-cargo-version.ts',
);

/**
 A manifest path the fixture writes, so the test shows the program reads the one it is told to.
 */
const MANIFEST = 'package/sample/app/Cargo.toml';

/**
 What the fixture's tags start with.
 */
const TAG_PREFIX = 'sample-v';

/**
 A branch ref, where every run is a dry run.
 */
const BRANCH_REF = 'refs/heads/ci/proof-run';

/**
 The version before a push, which every push case compares against.
 */
const BEFORE_VERSION = '0.9.0';

/**
 A newer version whose minor number is greater as a number and smaller as text.
 */
const AFTER_VERSION = '0.10.0';

/**
 The commit before a push, which the stand-in `git` holds; made up, a boundary value of the input.
 */
const BEFORE_SHA = 'a'.repeat(40,);

/**
 Repository URL the step fetches from and lists tags at.
 */
const REPOSITORY_URL = 'https://example.invalid/owner/repository';

/**
 The tag the after version publishes under.
 */
const RELEASE_TAG = `${TAG_PREFIX}${AFTER_VERSION}`;

/**
 A stand-in answer of `git ls-remote --tags` for a tag that exists.
 */
const TAG_LINE = `${'b'.repeat(40,)}\trefs/tags/${RELEASE_TAG}\n`;

/**
 The manifest text of one version.

 @param version - Version the `[package]` table declares

 @returns Manifest text

 @example
 ```ts
 const text = manifestText('0.10.0',);
 ```
 */
function manifestText(version: string,): string {
  return `[package]\nname = "sample"\nversion = "${version}"\n\n[dependencies]\nversion = "9.9.9"\n`;
}

/**
 Runs the detect step with the workflow's environment.

 @param options - The manifest to write, the event, and what the stand-in `git` answers

 @returns What the step left behind

 @example
 ```ts
 const run = await runDetect({ after: '0.10.0', before: '0.9.0', },);
 ```
 */
async function runDetect(
  {
    after = AFTER_VERSION,
    before = BEFORE_VERSION,
    beforeSha = BEFORE_SHA,
    eventName = 'push',
    ref = RELEASE_REF,
    inputDryRun = '',
    manifest = MANIFEST,
    answers = {},
  }: {
    readonly after?: string;
    readonly before?: string;
    readonly beforeSha?: string;
    readonly eventName?: string;
    readonly ref?: string;
    readonly inputDryRun?: string;
    readonly manifest?: string;
    readonly answers?: GitAnswers;
  } = {},
): Promise<ReleaseStepRun> {
  await using fixture = await createReleaseStepFixture();
  await fixture.writeFile({
    path: MANIFEST,
    text: manifestText(after,),
  },);
  await fixture.answerGit({
    show: manifestText(before,),
    ...answers,
  },);
  return await fixture.run({
    program: PROGRAM,
    env: {
      MANIFEST: manifest,
      TAG_PREFIX,
      BEFORE_SHA: beforeSha,
      EVENT_NAME: eventName,
      REF: ref,
      INPUT_DRY_RUN: inputDryRun,
      REPO_URL: REPOSITORY_URL,
    },
  },);
}

//endregion The program under test and the fixtures

await describe({
  name: 'release detection from a Cargo version',
  children: [
    describe({
      name: isReleasableVersion.name,
      children: [
        ...[
          '0.0.0',
          '0.2.0',
          '12.100.3000',
          '0.2.0-alpha.0',
          '0.2.0-alpha.12',
        ].map(function accepted(version: string,) {
          return it({
            name: `accepts ${version}`,
            fn: async function releasable() {
              expect(isReleasableVersion(version,),).toBe(true,);
            },
          },);
        },),
        ...[
          '',
          '1.2',
          '1.2.3.4',
          '01.2.3',
          '1.02.3',
          '1.2.3-rc.1',
          '1.2.3-alpha',
          '1.2.3-alpha.',
          '1.2.3-alpha.01',
          '1.2.3-alpha.1.2',
          '1.2.3-alpha.1+build',
          '1.2-alpha.1',
          '1.2.x',
          ' 1.2.3',
          '1..3',
        ].map(function refused(version: string,) {
          return it({
            name: `refuses ${JSON.stringify(version,)}`,
            fn: async function notReleasable() {
              expect(isReleasableVersion(version,),).toBe(false,);
            },
          },);
        },),
      ],
    },),
    describe({
      name: isNewerVersion.name,
      children: [
        it({
          name: 'orders versions by their numbers, with every alpha before its own version',
          fn: async function ordered() {
            /**
             Versions from the oldest to the newest. As text, and as GNU `sort --version-sort` orders them, some stand
             elsewhere.
             */
            const oldestFirst = [
              '0.1.0',
              '0.2.0-alpha.1',
              '0.2.0-alpha.2',
              '0.2.0-alpha.10',
              '0.2.0',
              '0.2.1-alpha.0',
              '0.2.1',
              '0.10.0-alpha.1',
              '0.10.0',
              '1.0.0',
            ];
            for (const [position, before,] of oldestFirst.entries()) {
              for (const [otherPosition, after,] of oldestFirst.entries()) {
                expect(isNewerVersion({
                  before,
                  after,
                },),).toBe(otherPosition > position,);
              }
            }
          },
        },),
        it({
          name: 'calls nothing newer than, or older than, text that is no version',
          fn: async function unreadable() {
            expect(isNewerVersion({
              before: 'main',
              after: AFTER_VERSION,
            },),).toBe(false,);
            expect(isNewerVersion({
              before: AFTER_VERSION,
              after: '1.0.0-rc.1',
            },),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: decideReleaseRun.name,
      children: [
        it({
          name: 'releases for real only for a push or a dispatch with dry-run false on main',
          fn: async function onlyMain() {
            /**
             Every combination of the inputs that decide it.
             */
            const real = [
              'push',
              'workflow_dispatch',
              'schedule',
            ].flatMap(function events(eventName: string,) {
              return [
                RELEASE_REF,
                BRANCH_REF,
              ].flatMap(function refs(ref: string,) {
                return [
                  '',
                  'true',
                  'false',
                ].filter(function releases(inputDryRun: string,) {
                  return !decideReleaseRun({
                    eventName,
                    ref,
                    inputDryRun,
                    versionChanged: true,
                    tagExists: false,
                  },)
                    .dryRun;
                },)
                  .map(function named(inputDryRun: string,) {
                    return [
                      eventName,
                      ref,
                      inputDryRun,
                    ];
                  },);
              },);
            },);
            expect(real,).toEqual([
              [
                'push',
                RELEASE_REF,
                '',
              ],
              [
                'push',
                RELEASE_REF,
                'true',
              ],
              [
                'push',
                RELEASE_REF,
                'false',
              ],
              [
                'workflow_dispatch',
                RELEASE_REF,
                'false',
              ],
            ],);
          },
        },),
        it({
          name: 'refuses only a dispatch from a branch that asks for a real release',
          fn: async function refusal() {
            expect(isRefusedDispatch({
              eventName: 'workflow_dispatch',
              ref: BRANCH_REF,
              inputDryRun: 'false',
            },),).toBe(true,);
            expect(isRefusedDispatch({
              eventName: 'workflow_dispatch',
              ref: RELEASE_REF,
              inputDryRun: 'false',
            },),).toBe(false,);
            expect(isRefusedDispatch({
              eventName: 'push',
              ref: BRANCH_REF,
              inputDryRun: 'false',
            },),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: 'the step',
      children: [
        it({
          name: 'builds a real release for a push on main whose version grew from 0.9.0 to 0.10.0',
          fn: async function buildsRealRelease() {
            const run = await runDetect();
            expect(run.status,).toBe(0,);
            expect(run.outputs,).toEqual({
              should_build: 'true',
              dry_run: 'false',
              version: AFTER_VERSION,
              tag: RELEASE_TAG,
              tag_exists: 'false',
            },);
            expect(run.stdout,).toContain(`before=${BEFORE_VERSION}\nafter=${AFTER_VERSION}\n`,);
            expect(run.gitCalls,).toContainEqual([
              'ls-remote',
              '--tags',
              REPOSITORY_URL,
              `refs/tags/${RELEASE_TAG}`,
            ],);
            expect(run.gitCalls,).toContainEqual([
              'show',
              `${BEFORE_SHA}:${MANIFEST}`,
            ],);
          },
        },),
        it({
          name: 'builds nothing for a push whose version did not change',
          fn: async function skipsSameVersion() {
            const run = await runDetect({
              after: BEFORE_VERSION,
              before: BEFORE_VERSION,
            },);
            expect(run.status,).toBe(0,);
            expect(run.outputs.should_build,).toBe('false',);
            expect(run.outputs.dry_run,).toBe('false',);
          },
        },),
        it({
          name: 'fails a push that lowers the version and writes no output',
          fn: async function refusesLowerVersion() {
            const run = await runDetect({
              after: BEFORE_VERSION,
              before: AFTER_VERSION,
            },);
            expect(run.status,).toBe(1,);
            expect(run.stdout,).toContain(`::error::Version went from '${AFTER_VERSION}' to '${BEFORE_VERSION}'; it must increase.`,);
            expect(run.outputs,).toEqual({},);
          },
        },),
        it({
          name: 'builds a real release for a push to an alpha version, tag and all',
          fn: async function buildsAlpha() {
            /**
             The first alpha of the version after the fixture's earlier one.
             */
            const alpha = `${AFTER_VERSION}-alpha.1`;
            const run = await runDetect({ after: alpha, },);
            expect(run.status,).toBe(0,);
            expect(run.outputs,).toEqual({
              should_build: 'true',
              dry_run: 'false',
              version: alpha,
              tag: `${TAG_PREFIX}${alpha}`,
              tag_exists: 'false',
            },);
          },
        },),
        it({
          name: 'builds the version after its alphas, and refuses an alpha after its version',
          fn: async function alphaBeforeVersion() {
            /**
             An alpha of the version the fixture releases.
             */
            const alpha = `${AFTER_VERSION}-alpha.1`;
            const finished = await runDetect({ before: alpha, },);
            expect(finished.status,).toBe(0,);
            expect(finished.outputs.should_build,).toBe('true',);
            const backwards = await runDetect({
              before: AFTER_VERSION,
              after: alpha,
            },);
            expect(backwards.status,).toBe(1,);
            expect(backwards.stdout,).toContain(`::error::Version went from '${AFTER_VERSION}' to '${alpha}'; it must increase.`,);
            expect(backwards.outputs,).toEqual({},);
          },
        },),
        it({
          name: 'fails a version with another suffix before it asks about any tag',
          fn: async function refusesSuffix() {
            const run = await runDetect({ after: '1.0.0-rc.1', },);
            expect(run.status,).toBe(1,);
            expect(run.stdout,).toContain(`::error::Version '1.0.0-rc.1' in ${MANIFEST} must be MAJOR.MINOR.PATCH or MAJOR.MINOR.PATCH-alpha.N.`,);
            expect(run.gitCalls.some(function lists(call: readonly string[],): boolean {
              return call[0] === 'ls-remote';
            },),).toBe(false,);
          },
        },),
        it({
          name: 'fails and names the manifest it cannot read',
          fn: async function refusesMissingManifest() {
            const run = await runDetect({ manifest: 'package/none/Cargo.toml', },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('::error::package/none/Cargo.toml could not be read',);
          },
        },),
        it({
          name: 'fetches a before commit the checkout lacks, and reads no earlier version when it has no manifest',
          fn: async function fetchesMissingCommit() {
            const run = await runDetect({
              answers: {
                catFileCommit: 1,
                catFileManifest: 1,
              },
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
          name: 'ends with the status of a fetch that fails, so nothing is released',
          fn: async function failedFetch() {
            const run = await runDetect({
              answers: {
                catFileCommit: 1,
                fetch: 128,
              },
            },);
            expect(run.status,).toBe(128,);
            expect(run.outputs,).toEqual({},);
          },
        },),
        ...[
          [
            'a first push, whose before commit is all zeros',
            '0'.repeat(40,),
          ],
          [
            'a dispatch, which carries no before commit',
            '',
          ],
        ].map(function noEarlier([title = '', beforeSha = '',]: readonly string[],) {
          return it({
            name: `reads no earlier version for ${title}`,
            fn: async function readsNone() {
              const run = await runDetect({ beforeSha, },);
              expect(run.status,).toBe(0,);
              expect(run.stdout,).toContain('before=\n',);
              expect(run.gitCalls.some(function asks(call: readonly string[],): boolean {
                return call[0] === 'cat-file';
              },),).toBe(false,);
            },
          },);
        },),
        it({
          name: 'builds a dry run for a dispatch from a branch, though the tag exists',
          fn: async function branchDispatch() {
            const run = await runDetect({
              eventName: 'workflow_dispatch',
              ref: BRANCH_REF,
              inputDryRun: 'true',
              beforeSha: '',
              answers: { lsRemote: TAG_LINE, },
            },);
            expect(run.status,).toBe(0,);
            expect(run.outputs,).toEqual({
              should_build: 'true',
              dry_run: 'true',
              version: AFTER_VERSION,
              tag: RELEASE_TAG,
              tag_exists: 'true',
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
          name: 'skips a real release whose tag exists and never fails it',
          fn: async function skipsExistingTag() {
            const run = await runDetect({ answers: { lsRemote: TAG_LINE, }, },);
            expect(run.status,).toBe(0,);
            expect(run.outputs.should_build,).toBe('false',);
            expect(run.outputs.tag_exists,).toBe('true',);
            expect(run.stdout,).toContain(`::notice::Tag ${RELEASE_TAG} already exists; skipping the release.`,);
          },
        },),
        it({
          name: 'reads a tag listing that fails as no tag, as the shell step did',
          fn: async function failedListing() {
            const run = await runDetect({ answers: { lsRemoteStatus: 128, }, },);
            expect(run.status,).toBe(0,);
            expect(run.outputs.tag_exists,).toBe('false',);
          },
        },),
      ],
    },),
  ],
},);
