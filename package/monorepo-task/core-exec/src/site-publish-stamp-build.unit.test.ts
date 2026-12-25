/**
 The stamp step of `.github/workflows/site-publish.yml` as built: `site-publish-stamp-build.ts` run on a disposable
 runner whose checkout is a real git repository, and the build id it stamps.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import spawn from 'nano-spawn';
import {
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  BUILD_COMMIT_DIGITS,
  BUILD_PATTERN,
  FULL_COMMIT_DIGITS,
  siteBuildId,
} from '../dist/final/node/testing-release-step-programs.mjs';
import { createStepFixture, } from './github-actions-step-fixture.ts';
import type { StepFixture, } from './github-actions-step-fixture-types.ts';
import { runStepProgram, } from './recording-stand-in-programs-fixture.ts';

/**
 Digits of the hour, minute and second fields of a build id.
 */
const TIME_FIELD_DIGITS = 2;

/**
 Milliseconds in one second, the finest field of a build id.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Runs one `git` command in the fixture's checkout, as nobody in particular.

 @param fixture - The disposable runner

 @param args - Arguments after `git`

 @returns What the command printed, without its last line break
 */
async function git(
  {
    fixture,
    args,
  }: {
    readonly fixture: StepFixture;
    readonly args: readonly string[];
  },
): Promise<string> {
  /**
   What the command printed.
   */
  const { stdout, } = await spawn(
    standingGitProgram,
    [
      '-c',
      'user.name=fixture',
      '-c',
      'user.email=fixture@example.invalid',
      ...args,
    ],
    {
      cwd: fixture.checkout,
      env: fixtureGitEnvironment(),
    },
  );
  return stdout;
}

/**
 Commits one change of the fixture's checkout.

 @param fixture - The disposable runner

 @param path - File to write

 @param text - Its content

 @returns The commit's full hash
 */
async function commitFile(
  {
    fixture,
    path,
    text,
  }: {
    readonly fixture: StepFixture;
    readonly path: string;
    readonly text: string;
  },
): Promise<string> {
  await writeFile(
    join(
      fixture.checkout,
      path,
    ),
    text,
  );
  await git({
    fixture,
    args: [
      'add',
      '--',
      path,
    ],
  },);
  await git({
    fixture,
    args: [
      'commit',
      '--quiet',
      '--message',
      path,
      '--',
      path,
    ],
  },);
  return await git({
    fixture,
    args: [
      'rev-parse',
      'HEAD',
    ],
  },);
}

/**
 Makes the checkout the step finds: two commits on `origin/main`, one commit on a side branch that is not on it, and
 `main` checked out.

 @param fixture - The disposable runner

 @returns The older commit of `origin/main`, its tip, and the side branch's commit
 */
async function makeHistory(fixture: StepFixture,): Promise<{
  readonly older: string;
  readonly tip: string;
  readonly side: string;
}> {
  await git({
    fixture,
    args: [
      'init',
      '--quiet',
      '--initial-branch=main',
    ],
  },);
  /**
   The commit the tests publish, which holds a file the tip does not.
   */
  const older = await commitFile({
    fixture,
    path: 'only-in-the-older-commit',
    text: 'older\n',
  },);
  await git({
    fixture,
    args: [
      'rm',
      '--quiet',
      '--',
      'only-in-the-older-commit',
    ],
  },);
  await git({
    fixture,
    args: [
      'commit',
      '--quiet',
      '--message',
      'remove the older file',
      '--',
      'only-in-the-older-commit',
    ],
  },);
  /**
   The newest commit of `origin/main`.
   */
  const tip = await git({
    fixture,
    args: [
      'rev-parse',
      'HEAD',
    ],
  },);
  await git({
    fixture,
    args: [
      'update-ref',
      'refs/remotes/origin/main',
      tip,
    ],
  },);
  await git({
    fixture,
    args: [
      'switch',
      '--quiet',
      '--create',
      'side',
    ],
  },);
  /**
   A commit `origin/main` does not hold.
   */
  const side = await commitFile({
    fixture,
    path: 'side',
    text: 'side\n',
  },);
  await git({
    fixture,
    args: [
      'switch',
      '--quiet',
      'main',
    ],
  },);
  return {
    older,
    tip,
    side,
  };
}

/**
 Runs the stamp step for one input.

 @param fixture - The disposable runner, with its history made

 @param env - The step's variables

 @returns What the step left and the commit checked out afterwards
 */
async function stamp(
  {
    fixture,
    env,
  }: {
    readonly fixture: StepFixture;
    readonly env: Readonly<Record<string, string>>;
  },
) {
  /**
   What the step left.
   */
  const run = await runStepProgram({
    fixture,
    program: 'site-publish-stamp-build.ts',
    env,
  },);
  /**
   The commit checked out after the step.
   */
  const head = await git({
    fixture,
    args: [
      'rev-parse',
      'HEAD',
    ],
  },);
  return {
    run,
    head,
  };
}

/**
 The instant a build id's fields name, to the second.

 @param build - A build id

 @returns Milliseconds since the epoch
 */
function instantOf(build: string,): number {
  /**
   The date and time fields, as written.
   */
  const [year = '', month = '', day = '', time = '',] = build.split('-',)[0]?.split('.',) ?? [];
  /**
   Hour, minute and second, two digits each.
   */
  const clock = [
    time.slice(
      0,
      TIME_FIELD_DIGITS,
    ),
    time.slice(
      TIME_FIELD_DIGITS,
      TIME_FIELD_DIGITS + TIME_FIELD_DIGITS,
    ),
    time.slice(TIME_FIELD_DIGITS + TIME_FIELD_DIGITS,),
  ].join(':',);
  return Date.parse(`${year}-${month}-${day}T${clock}Z`,);
}

/**
 Inputs that are not the full hash of a commit, each with what makes it so.
 */
const INPUTS_THAT_ARE_NOT_A_HASH: Readonly<Record<string, string>> = {
  'an empty input': '',
  'a short hash': 'a'.repeat(BUILD_COMMIT_DIGITS,),
  'an upper-case hash': 'A'.repeat(FULL_COMMIT_DIGITS,),
  'letters past f': 'g'.repeat(FULL_COMMIT_DIGITS,),
  'a hash and a line break': `${'a'.repeat(FULL_COMMIT_DIGITS,)}\n`,
  'a hash and one digit more': 'a'.repeat(FULL_COMMIT_DIGITS + 1,),
  'a branch name': 'main',
  'an option of git': '--upload-pack=true',
};

await describe({
  name: '',
  children: [
    describe({
      name: siteBuildId.name,
      children: [
        it({
          name: 'writes every field in UTC with its leading zero and ends with the first digits of the commit',
          fn: async () => {
            /**
             A commit whose first digits differ from the rest.
             */
            const commit = `${'1'.repeat(BUILD_COMMIT_DIGITS,)}${'2'.repeat(FULL_COMMIT_DIGITS - BUILD_COMMIT_DIGITS,)}`;
            /**
             The id of an instant whose month, day, hour, minute and second are each one digit.
             */
            const build = siteBuildId({
              commit,
              at: new Date('2026-01-02T03:04:05.999Z',),
            },);
            expect(build,).toBe(`2026.01.02.030405-${'1'.repeat(BUILD_COMMIT_DIGITS,)}`,);
            expect(BUILD_PATTERN.test(build,),).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: 'the stamp step',
      children: [
        it({
          name: 'checks out a commit of origin/main and stamps its build id from the clock',
          fn: async () => {
            await using fixture = await createStepFixture();
            /**
             The fixture's commits.
             */
            const { older, } = await makeHistory(fixture,);
            /**
             The second the step could not have started before.
             */
            const before = Math.floor(Date.now() / MILLISECONDS_PER_SECOND,) * MILLISECONDS_PER_SECOND;
            /**
             What the step left.
             */
            const { run, head, } = await stamp({
              fixture,
              env: { INPUT_COMMIT: older, },
            },);
            expect(run.stderr,).toBe('',);
            expect(run.status,).toBe(0,);
            expect(head,).toBe(older,);
            /**
             The stamped id, read from the line the step printed.
             */
            const build = run.stdout
              .slice('build '.length,)
              .trim();
            expect(run.stdout,).toBe(`build ${build}\n`,);
            expect(run.githubOutput,).toBe(`commit=${older}\nbuild=${build}\n`,);
            expect(BUILD_PATTERN.test(build,),).toBe(true,);
            expect(build.endsWith(`-${older.slice(0, BUILD_COMMIT_DIGITS,)}`,),).toBe(true,);
            expect(instantOf(build,),).toBeGreaterThanOrEqual(before,);
            expect(instantOf(build,),).toBeLessThanOrEqual(Date.now(),);
          },
        },),
        ...Object.entries(INPUTS_THAT_ARE_NOT_A_HASH,)
          .map(function refused([label, input,]: readonly [
            string,
            string,
          ],) {
            return it({
              name: `refuses ${label} before git reads it`,
              fn: async () => {
                await using fixture = await createStepFixture();
                /**
                 The fixture's commits.
                 */
                const { tip, } = await makeHistory(fixture,);
                /**
                 What the step left.
                 */
                const { run, head, } = await stamp({
                  fixture,
                  env: { INPUT_COMMIT: input, },
                },);
                expect(run.status,).toBe(1,);
                expect(run.stderr,).toContain(`is not a full ${FULL_COMMIT_DIGITS}-digit lowercase hex hash: '${input}'`,);
                expect(run.githubOutput,).toBe('',);
                expect(head,).toBe(tip,);
              },
            },);
          },),
        it({
          name: 'refuses a run that names no commit at all',
          fn: async () => {
            await using fixture = await createStepFixture();
            await makeHistory(fixture,);
            /**
             What the step left without the variable.
             */
            const { run, } = await stamp({
              fixture,
              env: {},
            },);
            expect(run.status,).toBe(1,);
            expect(run.githubOutput,).toBe('',);
          },
        },),
        it({
          name: 'refuses a commit that is not on origin/main and checks nothing out',
          fn: async () => {
            await using fixture = await createStepFixture();
            /**
             The fixture's commits.
             */
            const { side, tip, } = await makeHistory(fixture,);
            /**
             What the step left.
             */
            const { run, head, } = await stamp({
              fixture,
              env: { INPUT_COMMIT: side, },
            },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain(
              `git merge-base --is-ancestor ${side} origin/main answered 1, so this commit is not on origin/main and nothing was built`,
            );
            expect(run.githubOutput,).toBe('',);
            expect(head,).toBe(tip,);
          },
        },),
        it({
          name: 'refuses a hash no commit has, with what git said',
          fn: async () => {
            await using fixture = await createStepFixture();
            await makeHistory(fixture,);
            /**
             What the step left.
             */
            const { run, } = await stamp({
              fixture,
              env: { INPUT_COMMIT: '0'.repeat(FULL_COMMIT_DIGITS,), },
            },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('origin/main answered 128',);
            expect(run.githubOutput,).toBe('',);
          },
        },),
        it({
          name: 'refuses to stamp when the commit cannot be checked out',
          fn: async () => {
            await using fixture = await createStepFixture();
            /**
             The fixture's commits.
             */
            const { older, tip, } = await makeHistory(fixture,);
            // An untracked file where the commit to publish has a tracked one, which git will not overwrite.
            await writeFile(
              join(
                fixture.checkout,
                'only-in-the-older-commit',
              ),
              'untracked\n',
            );
            /**
             What the step left.
             */
            const { run, head, } = await stamp({
              fixture,
              env: { INPUT_COMMIT: older, },
            },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('so the commit to publish could not be checked out and nothing was built',);
            expect(run.stderr,).toContain('only-in-the-older-commit',);
            expect(run.githubOutput,).toBe('',);
            expect(head,).toBe(tip,);
          },
        },),
      ],
    },),
  ],
},);
