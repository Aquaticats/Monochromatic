/**
 Exercises the dependent-version-bump step of `.github/workflows/npm-release.yml`, `npm-release-dependent-bumps.ts`,
 through a subprocess with stand-in `pants` and `git`: which commands it runs, when it commits and pushes, and how it
 stops on a failure.

 The stand-ins print what each test tells them to print and record the argument vectors they were called with, so no test
 here claims what real Git or Pants does. The checked-in TypeScript is run directly, as the workflow runs it.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  createStepFixture,
  type StepRun,
} from './github-actions-step-fixture.ts';

//region The program under test and the stand-ins

/**
 The step program the workflow runs.
 */
const PROGRAM = join(import.meta.dirname, 'npm-release-dependent-bumps.ts',);

/**
 The branch the changesets action named after the ref.
 */
const REF_NAME = 'changesets';

/**
 The version pull request's branch.
 */
const VERSION_BRANCH = `changeset-release/${REF_NAME}`;

/**
 The target whose export writes the dependent version bumps.
 */
const VERSION_DEPENDENTS_TARGET = '//:changeset.version_dependents';

/**
 Commit message the step writes.
 */
const COMMIT_MESSAGE = 'chore(*): ripple dependent versions';

/**
 Source of a `pants` stand-in that records its arguments and ends with the given status.

 @param recordFile - File the arguments are appended to

 @param status - Status the program ends with

 @returns Node script source

 @example
 ```ts
 await fixture.writeProgram({ name: 'pants', source: recordingPants(calls, 0,), },);
 ```
 */
function recordingPants(recordFile: string, status: number,): string {
  return `
import { appendFileSync } from 'node:fs';
appendFileSync(${JSON.stringify(recordFile,)}, JSON.stringify(process.argv.slice(2,)) + '\\n');
process.exit(${String(status,)});
`;
}

/**
 Source of a `git` stand-in that records its arguments, answers the staged-diff question with a fixed status, and fails
 the other commands with the given status.

 @param recordFile - File the arguments are appended to

 @param diffStatus - Status of `git diff --cached --quiet`

 @param otherStatus - Status of every other Git command

 @returns Node script source

 @example
 ```ts
 await fixture.writeProgram({ name: 'git', source: recordingGit(calls, 1, 0,), },);
 ```
 */
function recordingGit(recordFile: string, diffStatus: number, otherStatus: number,): string {
  return `
import { appendFileSync } from 'node:fs';
const argv = process.argv.slice(2);
appendFileSync(${JSON.stringify(recordFile,)}, JSON.stringify(argv) + '\\n');
if (argv[0] === 'diff') process.exit(${String(diffStatus,)});
process.exit(${String(otherStatus,)});
`;
}

/**
 Reads file text, answering the empty string when the stand-in wrote no record file.
 */
async function readTextOrEmpty(file: string,): Promise<string> {
  try {
    return await readFile(file, 'utf8',);
  }
  catch (error) {
    return (error === undefined) ? '' : '';
  }
}

/**
 Reads the argument vectors one stand-in recorded.

 @param file - File the stand-in appended to

 @returns One argument vector per line, empty when the file does not exist

 @example
 ```ts
 const calls = await recordedCalls(file,);
 ```
 */
async function recordedCalls(file: string,): Promise<readonly (readonly string[])[]> {
  return (await readTextOrEmpty(file,)).split('\n',)
    .filter(function notEmpty(line: string,): boolean {
      return line !== '';
    },)
    .map(function parse(line: string,): readonly string[] {
      return JSON.parse(line,) as readonly string[];
    },);
}

/**
 Sets up the stand-ins and runs the step with the workflow's environment.

 @param options - What the stand-in `git` answers and what the stand-in `pants` exits with

 @returns What the step left behind, with the calls each stand-in recorded

 @example
 ```ts
 const { run, } = await runDependentBumps({ diffStatus: 0, },);
 ```
 */
async function runDependentBumps(
  {
    diffStatus = 0,
    gitOtherStatus = 0,
    pantsStatus = 0,
  }: {
    readonly diffStatus?: number;
    readonly gitOtherStatus?: number;
    readonly pantsStatus?: number;
  } = {},
): Promise<{
  readonly run: StepRun;
  readonly pantsCalls: readonly (readonly string[])[];
  readonly gitCalls: readonly (readonly string[])[];
}> {
  await using fixture = await createStepFixture();
  const pantsRecord = join(fixture.records, 'pants-calls.jsonl',);
  const gitRecord = join(fixture.records, 'git-calls.jsonl',);
  await fixture.writeProgram({
    name: 'pants',
    source: recordingPants(pantsRecord, pantsStatus,),
  },);
  await fixture.writeProgram({
    name: 'git',
    source: recordingGit(gitRecord, diffStatus, gitOtherStatus,),
  },);
  const run = await fixture.run({
    command: [process.execPath, PROGRAM,],
    env: { GITHUB_REF_NAME: REF_NAME, },
  },);
  return {
    run,
    pantsCalls: await recordedCalls(pantsRecord,),
    gitCalls: await recordedCalls(gitRecord,),
  };
}

//endregion The program under test and the stand-ins

await describe({
  name: 'npm-release-dependent-bumps',
  children: [
    it({
      name: 'runs the bump policy, rebases the bumps onto the version branch, and stops when nothing is staged',
      fn: async function stopsWhenNothingStaged() {
        const { run, pantsCalls, gitCalls, } = await runDependentBumps({ diffStatus: 0, },);
        expect(run.status,).toBe(0,);
        expect(pantsCalls,).toEqual([
          ['--no-pantsd', 'export-codegen', VERSION_DEPENDENTS_TARGET,],
        ],);
        expect(gitCalls,).toEqual([
          ['fetch', 'origin', VERSION_BRANCH,],
          ['reset', '--mixed', 'FETCH_HEAD',],
          ['add', '--all',],
          ['diff', '--cached', '--quiet',],
        ],);
      },
    },),
    it({
      name: 'commits the staged bumps as the bot and pushes them to the version branch',
      fn: async function commitsAndPushes() {
        const { run, gitCalls, } = await runDependentBumps({ diffStatus: 1, },);
        expect(run.status,).toBe(0,);
        expect(gitCalls.slice(4,),).toEqual([
          [
            '-c',
            'user.name=github-actions[bot]',
            '-c',
            'user.email=41898282+github-actions[bot]@users.noreply.github.com',
            'commit',
            '-m',
            COMMIT_MESSAGE,
          ],
          ['push', 'origin', `HEAD:${VERSION_BRANCH}`,],
        ],);
      },
    },),
    it({
      name: 'stops with the comparison status when the staged-diff question fails',
      fn: async function stopsOnDiffFailure() {
        const { run, gitCalls, } = await runDependentBumps({ diffStatus: 2, },);
        expect(run.status,).toBe(2,);
        expect(gitCalls.some(function isPush(call: readonly string[],): boolean {
          return call[0] === 'push';
        },),).toBe(false,);
      },
    },),
    it({
      name: 'stops before calling Git when the bump policy fails',
      fn: async function stopsOnPantsFailure() {
        const { run, gitCalls, } = await runDependentBumps({ pantsStatus: 3, },);
        expect(run.status,).toBe(3,);
        expect(gitCalls,).toEqual([],);
      },
    },),
    it({
      name: 'stops with the Git status when fetching the version branch fails',
      fn: async function stopsOnFetchFailure() {
        const { run, gitCalls, } = await runDependentBumps({ gitOtherStatus: 128, },);
        expect(run.status,).toBe(128,);
        expect(gitCalls,).toEqual([['fetch', 'origin', VERSION_BRANCH,],],);
      },
    },),
    it({
      name: 'fails when the environment names no ref',
      fn: async function failsWithoutRef() {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({
          name: 'pants',
          source: recordingPants(join(fixture.records, 'pants-calls.jsonl',), 0,),
        },);
        const run = await fixture.run({
          command: [process.execPath, PROGRAM,],
          env: {},
        },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('GITHUB_REF_NAME',);
      },
    },),
  ],
},);
