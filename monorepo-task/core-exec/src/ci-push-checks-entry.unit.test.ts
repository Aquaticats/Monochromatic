/**
 The check chooser run as the workflow runs it: the checked-in source, on a real Git history, with a stand-in `gh`
 answering the Actions API.

 The source is what runs here, not a built copy: the workflow starts `node package/monorepo-task/core-exec/src/
 choose-which-checks-a-push-needs.ts` right after checkout, with no dependency installed, so the checked-in TypeScript
 is the artifact that ships. Only `gh` is a stand-in, and it answers either from a JSON file or by refusing; `git` is
 the real program and the fixture history is real, so every range the check chooser names is a range Git computed.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { spawnSync, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { fixtureGitEnvironment, } from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

import {
  answerOf,
  gitIn,
  jobsAnswerOf,
  runsAnswerOf,
  STAND_IN_GH,
} from './ci-push-checks-chooser-fixture.ts';
import {
  CHECK_CATALOGUE,
  READ_ATTEMPTS,
  RECORDING_CONCLUSIONS,
  recordStepNameOf,
  RUN_LIST_PAGE_SIZE,
  RUNS_READ_LIMIT,
} from '../dist/final/node/ci-push-checks-testing.mjs';

//region The program under test, and the two records its output keeps

/**
 The step under test, run as the workflow runs it.
 */
const PROGRAM = join(import.meta.dirname, 'choose-which-checks-a-push-needs.ts',);

/**
 The sentinel a run that refuses must leave the output file with: a refusal writes no line at all.
 */
const OUTPUT_SENTINEL = 'previous=value\n';

/**
 The workflow file the check chooser lists its past runs under, which the plan is told instead of reading GitHub's own
 reference.
 */
const WORKFLOW_FILE = 'push-checks.yml';

/**
 How many checks of the catalogue a push can start, which are the ones whose records a push reads.
 */
const PUSH_CHECK_COUNT = CHECK_CATALOGUE.filter(function runsOnAPush(check,): boolean {
  return check.nightly !== true;
},).length;

//endregion The program under test, and the two records its output keeps

//region The requests one plan makes, and runs a newer push replaced

/**
 The path every run list and count of the stand-in starts with.
 */
const RUNS_PATH = `repos/Example/Repository/actions/workflows/${WORKFLOW_FILE}/runs?branch=main&event=push`;

/**
 The lists of finished runs one plan asks for, in sorted order: it asks for them at once, so their order in the call log
 is not fixed.
 */
const RUN_LIST_CALLS: readonly string[] = RECORDING_CONCLUSIONS.map(function listCallOf(conclusion: string,): string {
  return `${RUNS_PATH}&status=${conclusion}&per_page=${String(RUN_LIST_PAGE_SIZE,)}`;
},)
  .toSorted();

/**
 The read of one run's jobs.
 */
function jobsCallOf(id: number,): string {
  return `repos/Example/Repository/actions/runs/${String(id,)}/jobs?filter=latest&per_page=100`;
}

/**
 The count of every push run since one moment.
 */
function countCallOf(since: string,): string {
  return `${RUNS_PATH}&created=${encodeURIComponent(`>=${new Date(since,).toISOString()}`,)}&per_page=1`;
}

/**
 Runs a newer push replaced while they waited, which conclude `cancelled` with no job.

 @param options - how many, the first one's identifier, and the head they were started for

 @returns the runs

 @example
 ```ts
 replacedRunsOf({ count: 2, firstId: 1, headSha: 'a'.repeat(40) });
 ```
 */
function replacedRunsOf({
  count,
  firstId,
  headSha,
}: {
  readonly count: number;
  readonly firstId: number;
  readonly headSha: string;
},): readonly {
  readonly id: number;
  readonly headSha: string;
  readonly conclusion: string;
}[] {
  return Array.from(
    { length: count, },
    function replacedAt(_nothing: unknown, at: number,) {
      return {
        id: firstId + at,
        headSha,
        conclusion: 'cancelled',
      };
    },
  );
}

/**
 Gives each run of a list the creation moment a newest-first list would: a second before the run in front of it.

 @param runs - the runs, newest first

 @returns each run with its creation moment

 @example
 ```ts
 createdNewestFirst([{ id: 2 }, { id: 1 }]);
 ```
 */
function createdNewestFirst<const Run,>(runs: readonly Run[],): readonly (Run & { readonly createdAt: string; })[] {
  /**
   The moment the newest run of a list was created at.
   */
  const newest = Date.parse('2026-12-24T12:00:00Z',);
  return runs.map(function createdAtPlace(run: Run, at: number,): Run & { readonly createdAt: string; } {
    return {
      ...run,
      createdAt: new Date(newest - (at * 1_000),).toISOString(),
    };
  },);
}

//endregion The requests one plan makes, and runs a newer push replaced

//region The fixture repository

/**
 What a fixture's own Git history holds: the folder a commit changes, and the file it writes there.
 */
type FixtureCommit = {
  /**
   The commit's message, which names the arm in a failure.
   */
  readonly message: string;
  /**
   The file's repository-relative path.
   */
  readonly path: string;
  /**
   The file's text.
   */
  readonly text: string;
};

/**
 The commits every fixture starts with: a workspace package, a crate that names it by path, and one document.
 */
const FIRST_COMMITS: readonly FixtureCommit[] = [
  {
    message: 'first',
    path: 'package/logger/core/package.json',
    text: '{"name":"@monochromatic-dev/logger-core","dependencies":{}}\n',
  },
  {
    message: 'second',
    path: 'package/runner/core/package.json',
    text: '{"name":"@monochromatic-dev/runner-core","dependencies":{"@monochromatic-dev/logger-core":"workspace:*"}}\n',
  },
  {
    message: 'third',
    path: 'package/logger/core/src/wait.ts',
    text: 'export const wait = 1;\n',
  },
  {
    message: 'fourth',
    path: 'doc/decision/logger-fuzzing.md',
    text: '# fuzzing\n',
  },
  {
    message: 'fifth',
    path: 'package/runner/core/src/run.ts',
    text: 'export const run = 1;\n',
  },
];

/**
 A fixture repository, its own `HOME` and `XDG_RUNTIME_DIR`, the two stand-in programs, and the output file a run of the
 plan appends to.
 */
type Fixture = AsyncDisposable & {
  /**
   The fixture's own folder.
   */
  readonly folder: string;
  /**
   The checkout the check chooser runs in.
   */
  readonly checkout: string;
  /**
   Every commit the fixture made, newest last.
   */
  readonly commits: readonly string[];
  /**
   The output file a run appends to, which starts with the sentinel a refusal must leave alone.
   */
  readonly output: string;
  /**
   Where every `gh` call is recorded.
   */
  readonly ghCalls: string;
  /**
   One commit's own committer date, as a run list states a run's creation moment.
   */
  readonly committedAt: (commit: string) => Promise<string>;
  /**
   Writes one answer file for the stand-in `gh`.
   */
  readonly answer: (name: string, text: string) => Promise<void>;
};

/**
 Creates one fixture repository, its own home, both stand-in programs and its answer folder.

 @returns the fixture; declare it with `await using`

 @example
 ```ts
 await using fixture = await createFixture();
 ```
 */
async function createFixture(): Promise<Fixture> {
  /**
   The fixture's own folder, under the harness scratch root and never the system temporary directory.
   */
  const folder = await mkdtemp(join(scratchRoot(), 'ci-push-checks-',),);
  await chmod(folder, 0o700,);
  /**
   The checkout the check chooser runs in.
   */
  const checkout = join(folder, 'checkout',);
  /**
   The folder the stand-in `gh` and the stand-in `git` live in, which goes first on `PATH`.
   */
  const standIn = join(folder, 'stand-in',);
  /**
   The folder the stand-in `gh` reads its answers from.
   */
  const answers = join(folder, 'answers',);
  await mkdir(checkout,);
  await mkdir(standIn, { mode: 0o700, },);
  await mkdir(answers, { mode: 0o700, },);
  await mkdir(join(folder, 'home',),);
  await writeFile(join(standIn, 'gh',), STAND_IN_GH,);
  await chmod(join(standIn, 'gh',), 0o755,);
  /**
   The output file a run appends to, which starts with the sentinel.
   */
  const output = join(folder, 'output',);
  await writeFile(output, OUTPUT_SENTINEL,);
  /**
   Where every `gh` call is recorded.
   */
  const ghCalls = join(folder, 'gh-calls',);
  await writeFile(ghCalls, '',);

  await gitIn({
    folder,
    checkout,
    args: ['init', '--quiet', '--initial-branch=main', '.',],
  },);
  /**
   Every commit the fixture made, newest last.
   */
  const commits: string[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- each commit is made from the tree of the one before it, so the history has to be built in order. */
  for (const commit of FIRST_COMMITS) {
    /**
     The file's own folder inside the checkout.
     */
    const parent = join(checkout, commit.path,);
    await mkdir(join(parent, '..',), { recursive: true, },);
    await writeFile(join(checkout, commit.path,), commit.text,);
    await gitIn({
      folder,
      checkout,
      args: ['add', '--', commit.path,],
    },);
    /**
     The tree this commit writes, which a headless fixture can commit without the commit service.
     */
    const tree = (await gitIn({
      folder,
      checkout,
      args: ['write-tree',],
    },)).stdout.trim();
    /**
     What the commit's parent is, which is the previous commit once there is one.
     */
    const parents = commits.length === 0 ? [] : ['-p', commits.at(-1) ?? '',];
    /**
     The commit itself.
     */
    const made = (await gitIn({
      folder,
      checkout,
      args: ['commit-tree', tree, ...parents, '-m', commit.message,],
    },)).stdout.trim();
    await gitIn({
      folder,
      checkout,
      args: ['update-ref', 'refs/heads/main', made,],
    },);
    commits.push(made,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return {
    folder,
    checkout,
    commits,
    output,
    ghCalls,
    async committedAt(commit: string,): Promise<string> {
      return (await gitIn({
        folder,
        checkout,
        args: [
          'log',
          '-1',
          '--format=%cI',
          commit,
        ],
      },)).stdout.trim();
    },
    async answer(name: string, text: string,): Promise<void> {
      await writeFile(join(answers, name,), text,);
    },
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(folder, { recursive: true, force: true, },);
    },
  };
}

/**
 One run of the plan, as a workflow step would start it.

 @param options - the fixture and the environment the step's own words set

 @returns its status, its output, and what the step wrote to the output file

 @example
 ```ts
 await runPlan({ fixture, environment: { CI_PUSH_CHECKS_EVENT: 'push' } });
 ```
 */
async function runPlan({
  fixture,
  environment,
}: {
  readonly fixture: Fixture;
  readonly environment: Readonly<Record<string, string>>;
},): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
  readonly output: string;
  readonly ghCalls: readonly string[];
}> {
  /**
   What the step answered, with the stand-in `gh` first on the path it is given.
   */
  const done = spawnSync(
    process.execPath,
    [PROGRAM,],
    {
      cwd: fixture.checkout,
      encoding: 'utf8',
      env: {
        ...fixtureGitEnvironment({
          leadingSearchDirectories: [join(fixture.folder, 'stand-in',),],
        }),
        HOME: join(fixture.folder, 'home',),
        GIT_CONFIG_GLOBAL: join(fixture.folder, 'missing-global-config',),
        GITHUB_OUTPUT: fixture.output,
        GITHUB_REPOSITORY: 'Example/Repository',
        CI_PUSH_CHECKS_WORKFLOW_FILE: WORKFLOW_FILE,
        STAND_IN_GH_ANSWERS: join(fixture.folder, 'answers',),
        STAND_IN_GH_CALLS: fixture.ghCalls,
        ...environment,
      },
    },
  );
  return {
    status: done.status ?? 1,
    stdout: done.stdout,
    stderr: done.stderr,
    output: await readFile(fixture.output, 'utf8',),
    ghCalls: (await readFile(fixture.ghCalls, 'utf8',)).split('\n',)
      .filter(function hasText(line: string,): boolean {
        return line !== '';
      },),
  };
}

//endregion The fixture repository


await describe({
  name: '',
  children: [
    //region A push to main

    describe({
      name: 'a push to main',
      children: [
        it({
          name: 'names the recorded commit as the range of a check whose dependency changed, and reads no other run',
          fn: async () => {
            await using fixture = await createFixture();
            /**
             The commit this push validates, which is the fixture's newest.
             */
            const head = fixture.commits.at(-1) ?? '';
            /**
             The commit an earlier run recorded for every check.
             */
            const recorded = fixture.commits.at(0,) ?? '';
            await fixture.answer('runs.json', runsAnswerOf({
              runs: [
                { id: 70, headSha: head, createdAt: await fixture.committedAt(head,), },
                { id: 71, headSha: recorded, createdAt: await fixture.committedAt(recorded,), },
              ],
            },),);
            await fixture.answer('jobs-70.json', jobsAnswerOf({ jobs: [[],], },),);
            await fixture.answer('jobs-71.json', jobsAnswerOf({
              jobs: [[
                { name: 'record build-logger-core ci-push-checks-task-v1', conclusion: 'success', },
                { name: 'record unit-logger-core ci-push-checks-task-v1', conclusion: 'success', },
                { name: 'record unit-p-map ci-push-checks-task-v1', conclusion: 'success', },
                { name: 'record build-p-map ci-push-checks-task-v1', conclusion: 'failure', },
              ],],
            },),);
            /**
             What the step answered for a push that changed a document plus the newest commit.
             */
            const run = await runPlan({
              fixture,
              environment: {
                CI_PUSH_CHECKS_EVENT: 'push',
                CI_PUSH_CHECKS_REF: 'refs/heads/main',
                CI_PUSH_CHECKS_HEAD: head,
                CI_PUSH_CHECKS_RUN_ID: '70',
              },
            },);
            expect(run.status,).toBe(0,);
            expect(run.output.startsWith(OUTPUT_SENTINEL,),).toBe(true,);
            expect(answerOf({ output: run.output, name: 'event', },),).toBe('push',);
            expect(answerOf({ output: run.output, name: 'check-build-logger-core-since', },),).toBe(recorded,);
            expect(answerOf({ output: run.output, name: 'check-build-logger-core-runs', },),).toBe('true',);
            expect(answerOf({ output: run.output, name: 'check-build-p-map-runs', },),).toBe('true',);
            expect(answerOf({ output: run.output, name: 'check-build-p-map-record', },),).toBe('on-success',);
            expect(answerOf({ output: run.output, name: 'check-logger-fuzz-runs', },),).toBe('true',);
            expect(answerOf({ output: run.output, name: 'check-unit-p-map-record', },),).toBe('always',);
            expect(answerOf({ output: run.output, name: 'check-unit-p-map-runs', },),).toBe('false',);
            expect(answerOf({ output: run.output, name: 'check-unit-container-limit-core-runs', },),).toBe('true',);
            /**
             The calls the check chooser made: the two lists, one jobs read and the count, and no more.
             */
            expect(run.ghCalls.slice(0, RUN_LIST_CALLS.length,).toSorted(),).toStrictEqual(RUN_LIST_CALLS,);
            expect(run.ghCalls.slice(RUN_LIST_CALLS.length,),).toStrictEqual([
              jobsCallOf(71,),
              countCallOf(await fixture.committedAt(recorded,),),
            ],);
          },
        },),
        it({
          name: 'reads the whole tree for a quick check when every read of the run list fails, and fails a heavy check instead of running it',
          fn: async () => {
            await using fixture = await createFixture();
            /**
             The commit this push validates.
             */
            const head = fixture.commits.at(-1) ?? '';
            /**
             What the step answered when the stand-in refused every call.
             */
            const run = await runPlan({
              fixture,
              environment: {
                CI_PUSH_CHECKS_EVENT: 'push',
                CI_PUSH_CHECKS_REF: 'refs/heads/main',
                CI_PUSH_CHECKS_HEAD: head,
                STAND_IN_GH_REFUSE: 'always',
              },
            },);
            expect(run.status,).toBe(0,);
            expect(answerOf({ output: run.output, name: 'check-lint-runs', },),).toBe('true',);
            expect(answerOf({ output: run.output, name: 'check-lint-since', },),).toBe('whole-tree',);
            expect(answerOf({ output: run.output, name: 'check-build-logger-core-fail', },),).toBe('true',);
            expect(answerOf({ output: run.output, name: 'check-build-logger-core-runs', },),).toBe('false',);
            expect(answerOf({ output: run.output, name: 'checks-failed', },),).toContain('build-logger-core',);
            // A push starts no macOS job and so no push run holds a pass for one: nothing about it is unreadable.
            expect(answerOf({ output: run.output, name: 'check-semantic-bridge-macos-fail', },),).toBe('false',);
            expect(answerOf({ output: run.output, name: 'checks-failed', },),).not.toContain('semantic-bridge-macos',);
            expect(answerOf({ output: run.output, name: 'records', },),).toContain('could not be looked for',);
            /**
             How many attempts each list was given, which is the retry the check chooser promises.
             */
            expect(run.ghCalls.length,).toBe(RUN_LIST_CALLS.length * READ_ATTEMPTS,);
          },
        },),
        it({
          name: 'reads the whole tree when the run list is empty, and asks for no job at all',
          fn: async () => {
            await using fixture = await createFixture();
            /**
             The commit this push validates.
             */
            const head = fixture.commits.at(-1) ?? '';
            await fixture.answer('runs.json', runsAnswerOf({ runs: [], },),);
            /**
             What the step answered when the store held no run of this workflow.
             */
            const run = await runPlan({
              fixture,
              environment: {
                CI_PUSH_CHECKS_EVENT: 'push',
                CI_PUSH_CHECKS_REF: 'refs/heads/main',
                CI_PUSH_CHECKS_HEAD: head,
              },
            },);
            expect(run.status,).toBe(0,);
            expect(answerOf({ output: run.output, name: 'check-forbidden-strings-since', },),).toBe('whole-tree',);
            expect(answerOf({ output: run.output, name: 'check-forbidden-strings-runs', },),).toBe('true',);
            expect(run.ghCalls.toSorted(),).toStrictEqual(RUN_LIST_CALLS,);
          },
        },),
        it({
          name: 'keeps a check skipped from a carried pass whose own run is not in the list, and advances the pass to this head',
          fn: async () => {
            await using fixture = await createFixture();
            const head = fixture.commits.at(-1,) ?? '';
            const old = fixture.commits.at(2,) ?? '';
            const passedAt = Math.floor(Date.parse(await fixture.committedAt(head,)) / 1_000,);
            await fixture.answer('runs.json', runsAnswerOf({
              runs: [{ id: 90, headSha: head, createdAt: await fixture.committedAt(head,), },],
            },),);
            await fixture.answer('jobs-90.json', jobsAnswerOf({
              jobs: [[
                { name: `record build-logger-core ci-push-checks-task-v1 passed=${old} passedAt=${String(passedAt,)}`, conclusion: 'success', },
              ],],
            },),);
            const run = await runPlan({
              fixture,
              environment: {
                CI_PUSH_CHECKS_EVENT: 'push',
                CI_PUSH_CHECKS_REF: 'refs/heads/main',
                CI_PUSH_CHECKS_HEAD: head,
                CI_PUSH_CHECKS_RUN_ID: '99',
              },
            },);
            expect(run.status,).toBe(0,);
            expect(answerOf({ output: run.output, name: 'check-build-logger-core-runs', },),).toBe('false',);
            expect(answerOf({ output: run.output, name: 'check-build-logger-core-since', },),).toBe(old,);
            expect(answerOf({ output: run.output, name: 'check-build-logger-core-carry', },),).toBe(`passed=${head}`,);
            expect(run.ghCalls.slice(0, RUN_LIST_CALLS.length,).toSorted(),).toStrictEqual(RUN_LIST_CALLS,);
            expect(run.ghCalls.slice(RUN_LIST_CALLS.length,),).toStrictEqual([
              jobsCallOf(90,),
              countCallOf(await fixture.committedAt(head,),),
            ],);
          },
        },),
        it({
          name: 'keeps a failed or replaced check at its older carried pass and starts it on a change since, naming the old commit in the reason',
          fn: async () => {
            await using fixture = await createFixture();
            const head = fixture.commits.at(-1,) ?? '';
            const old = fixture.commits.at(1,) ?? '';
            const passedAt = Math.floor(Date.parse(await fixture.committedAt(old,)) / 1_000,);
            await fixture.answer('runs.json', runsAnswerOf({
              runs: [{ id: 90, headSha: head, createdAt: await fixture.committedAt(head,), },],
            },),);
            await fixture.answer('jobs-90.json', jobsAnswerOf({
              jobs: [[
                { name: `record build-logger-core ci-push-checks-task-v1 passed=${old} passedAt=${String(passedAt,)}`, conclusion: 'success', },
              ],],
            },),);
            const run = await runPlan({
              fixture,
              environment: {
                CI_PUSH_CHECKS_EVENT: 'push',
                CI_PUSH_CHECKS_REF: 'refs/heads/main',
                CI_PUSH_CHECKS_HEAD: head,
                CI_PUSH_CHECKS_RUN_ID: '99',
              },
            },);
            expect(run.status,).toBe(0,);
            expect(answerOf({ output: run.output, name: 'check-build-logger-core-runs', },),).toBe('true',);
            expect(answerOf({ output: run.output, name: 'check-build-logger-core-since', },),).toBe(old,);
            expect(answerOf({ output: run.output, name: 'check-build-logger-core-record', },),).toBe('on-success',);
            expect(answerOf({ output: run.output, name: 'check-build-logger-core-reason', },),).toBe(
              `reads package/logger/core/src/wait.ts since ${old.slice(0, 7,)}`,
            );
            expect(answerOf({ output: run.output, name: 'check-build-logger-core-carry', },),).toBe(`passed=${old} passedAt=${String(passedAt,)}`,);
          },
        },),
        it({
          name: 'ignores a record step of a run whose commit this head does not descend from, and asks for no job of it',
          fn: async () => {
            await using fixture = await createFixture();
            const head = fixture.commits.at(-1,) ?? '';
            const tree = (await gitIn({
              folder: fixture.folder,
              checkout: fixture.checkout,
              args: ['rev-parse', `${fixture.commits.at(1,) ?? ''}^{tree}`,],
            },)).stdout.trim();
            const side = (await gitIn({
              folder: fixture.folder,
              checkout: fixture.checkout,
              args: ['commit-tree', tree, '-p', fixture.commits.at(0,) ?? '', '-m', 'side',],
            },)).stdout.trim();
            await fixture.answer('runs.json', runsAnswerOf({
              runs: [{ id: 90, headSha: side, createdAt: await fixture.committedAt(head,), },],
            },),);
            await fixture.answer('jobs-90.json', jobsAnswerOf({
              jobs: [[
                { name: 'record build-logger-core ci-push-checks-task-v1', conclusion: 'success', },
              ],],
            },),);
            const run = await runPlan({
              fixture,
              environment: {
                CI_PUSH_CHECKS_EVENT: 'push',
                CI_PUSH_CHECKS_REF: 'refs/heads/main',
                CI_PUSH_CHECKS_HEAD: head,
                CI_PUSH_CHECKS_RUN_ID: '99',
              },
            },);
            expect(run.status,).toBe(0,);
            expect(answerOf({ output: run.output, name: 'check-build-logger-core-since', },),).toBe('whole-tree',);
            expect(answerOf({ output: run.output, name: 'check-build-logger-core-runs', },),).toBe('true',);
            // The run of another line is listed and counted from, and its jobs are never asked for.
            expect(run.ghCalls.slice(RUN_LIST_CALLS.length,),).toStrictEqual([countCallOf(await fixture.committedAt(head,),),],);
          },
        },),
        it({
          name: 'finds an ancestor run behind newer non-ancestor pushes in the one run-list page, so a delayed plan keeps its record',
          fn: async () => {
            await using fixture = await createFixture();
            const head = fixture.commits.at(-1,) ?? '';
            const recorded = fixture.commits.at(2,) ?? '';
            const tree = (await gitIn({
              folder: fixture.folder,
              checkout: fixture.checkout,
              args: ['rev-parse', `${fixture.commits.at(1,) ?? ''}^{tree}`,],
            },)).stdout.trim();
            const side = (await gitIn({
              folder: fixture.folder,
              checkout: fixture.checkout,
              args: ['commit-tree', tree, '-p', fixture.commits.at(0,) ?? '', '-m', 'side',],
            },)).stdout.trim();
            const headAt = await fixture.committedAt(head,);
            const recordedAt = await fixture.committedAt(recorded,);
            const runs = [];
            for (let at = 0; at < 25; at += 1) {
              runs.push({ id: 100 + at, headSha: side, createdAt: headAt, });
            }
            runs.push({ id: 71, headSha: recorded, createdAt: recordedAt, });
            await fixture.answer('runs.json', runsAnswerOf({ runs, },),);
            await fixture.answer('jobs-71.json', jobsAnswerOf({
              jobs: [[
                { name: 'record build-logger-core ci-push-checks-task-v1', conclusion: 'success', },
              ],],
            },),);
            const run = await runPlan({
              fixture,
              environment: {
                CI_PUSH_CHECKS_EVENT: 'push',
                CI_PUSH_CHECKS_REF: 'refs/heads/main',
                CI_PUSH_CHECKS_HEAD: head,
                CI_PUSH_CHECKS_RUN_ID: '99',
              },
            },);
            expect(run.status,).toBe(0,);
            expect(answerOf({ output: run.output, name: 'check-build-logger-core-since', },),).toBe(recorded,);
            expect(answerOf({ output: run.output, name: 'check-build-logger-core-runs', },),).toBe('false',);
            expect(run.ghCalls.slice(0, RUN_LIST_CALLS.length,).toSorted(),).toStrictEqual(RUN_LIST_CALLS,);
            expect(run.ghCalls.slice(RUN_LIST_CALLS.length,),).toStrictEqual([
              jobsCallOf(71,),
              countCallOf(recordedAt,),
            ],);
          },
        },),
        it({
          name: 'refuses a carried pass whose commit is not an ancestor of this head, so no pass can be invented by a state token',
          fn: async () => {
            await using fixture = await createFixture();
            const head = fixture.commits.at(-1,) ?? '';
            const tree = (await gitIn({
              folder: fixture.folder,
              checkout: fixture.checkout,
              args: ['rev-parse', `${fixture.commits.at(1,) ?? ''}^{tree}`,],
            },)).stdout.trim();
            const side = (await gitIn({
              folder: fixture.folder,
              checkout: fixture.checkout,
              args: ['commit-tree', tree, '-p', fixture.commits.at(0,) ?? '', '-m', 'side',],
            },)).stdout.trim();
            const passedAt = Math.floor(Date.parse(await fixture.committedAt(head,)) / 1_000,);
            await fixture.answer('runs.json', runsAnswerOf({
              runs: [{ id: 90, headSha: head, createdAt: await fixture.committedAt(head,), },],
            },),);
            await fixture.answer('jobs-90.json', jobsAnswerOf({
              jobs: [[
                { name: `record build-logger-core ci-push-checks-task-v1 passed=${side} passedAt=${String(passedAt,)}`, conclusion: 'success', },
              ],],
            },),);
            const run = await runPlan({
              fixture,
              environment: {
                CI_PUSH_CHECKS_EVENT: 'push',
                CI_PUSH_CHECKS_REF: 'refs/heads/main',
                CI_PUSH_CHECKS_HEAD: head,
                CI_PUSH_CHECKS_RUN_ID: '99',
              },
            },);
            expect(run.status,).toBe(0,);
            expect(answerOf({ output: run.output, name: 'check-build-logger-core-since', },),).toBe('whole-tree',);
            expect(answerOf({ output: run.output, name: 'check-build-logger-core-runs', },),).toBe('true',);
            expect(answerOf({ output: run.output, name: 'check-build-logger-core-carry', },),).toBe('',);
          },
        },),
        it({
          name: 'calls unreadable only the checks a failed read of an older run could have answered',
          fn: async () => {
            await using fixture = await createFixture();
            const head = fixture.commits.at(-1,) ?? '';
            const newer = fixture.commits.at(3,) ?? '';
            const older = fixture.commits.at(1,) ?? '';
            await fixture.answer('runs.json', runsAnswerOf({
              runs: [
                { id: 80, headSha: newer, createdAt: await fixture.committedAt(newer,), },
                { id: 81, headSha: older, createdAt: await fixture.committedAt(older,), },
              ],
            },),);
            /**
             The newer run lists a record step for each check it knew, run or skipped, and none for build-p-map, as a run
             from before that check was added does. It ended red, which takes nothing from the record steps that ran. Run
             81 has no answer file, so every read of it fails.
             */
            /**
             The checks of another system that no push starts, so no push run holds a pass for them. The Windows crate tests
             are the two checks of another system a push does start.
             */
            const otherSystems = CHECK_CATALOGUE.filter(function isOtherSystem(check,): boolean {
              return (check.platform !== 'linux')
                && (!['windows-crate-tests', 'windows-firewall-tests',].includes(check.id,));
            },);
            /**
             The checks whose carry steps the newer run lists as skipped, each under the marker it has today.
             */
            const listedUnrun = CHECK_CATALOGUE.filter(function isListed(check,): boolean {
              return (check.id === 'unit-logger-core') || (check.id === 'lint') || otherSystems.includes(check,);
            },);
            await fixture.answer('jobs-80.json', jobsAnswerOf({
              jobConclusion: 'failure',
              jobs: [[
                { name: 'record build-logger-core ci-push-checks-task-v1', conclusion: 'success', },
                ...listedUnrun.map(function skippedCarryOf(check,) {
                  return { name: `${recordStepNameOf({ check, },)} `, conclusion: 'skipped', };
                },),
              ],],
            },),);
            const run = await runPlan({
              fixture,
              environment: {
                CI_PUSH_CHECKS_EVENT: 'push',
                CI_PUSH_CHECKS_REF: 'refs/heads/main',
                CI_PUSH_CHECKS_HEAD: head,
                CI_PUSH_CHECKS_RUN_ID: '99',
              },
            },);
            expect(run.status,).toBe(0,);
            // A check an earlier read answered keeps its record.
            expect(answerOf({ output: run.output, name: 'check-build-logger-core-since', },),).toBe(newer,);
            expect(answerOf({ output: run.output, name: 'check-build-logger-core-fail', },),).toBe('false',);
            // A check the unread run could hold a pass for is unreadable.
            expect(answerOf({ output: run.output, name: 'check-unit-logger-core-fail', },),).toBe('true',);
            expect(answerOf({ output: run.output, name: 'check-lint-reason', },),).toContain('could not be read',);
            // No push run starts a macOS or Windows job, so no run holds a pass for one.
            expect(otherSystems.length,).toBeGreaterThan(0,);
            for (const { id, } of otherSystems) {
              expect(answerOf({ output: run.output, name: `check-${id}-fail`, },),).toBe('false',);
              expect(answerOf({ output: run.output, name: `check-${id}-reason`, },),).toContain('macOS and Windows jobs run on the daily schedule only',);
            }
            // A check no newer run lists was added after the unread run, so that run cannot hold a pass for it either.
            expect(answerOf({ output: run.output, name: 'check-build-p-map-fail', },),).toBe('false',);
            expect(answerOf({ output: run.output, name: 'check-build-p-map-runs', },),).toBe('true',);
            expect(answerOf({ output: run.output, name: 'check-build-p-map-since', },),).toBe('whole-tree',);
          },
        },),
        it({
          name: 'takes no word about which checks exist from a newer run that lists no record step, such as a replaced waiting run',
          fn: async () => {
            await using fixture = await createFixture();
            const head = fixture.commits.at(-1,) ?? '';
            const newer = fixture.commits.at(3,) ?? '';
            const older = fixture.commits.at(1,) ?? '';
            await fixture.answer('runs.json', runsAnswerOf({
              runs: [
                { id: 80, headSha: newer, createdAt: await fixture.committedAt(newer,), },
                { id: 81, headSha: older, createdAt: await fixture.committedAt(older,), },
              ],
            },),);
            await fixture.answer('jobs-80.json', jobsAnswerOf({ jobs: [], },),);
            const run = await runPlan({
              fixture,
              environment: {
                CI_PUSH_CHECKS_EVENT: 'push',
                CI_PUSH_CHECKS_REF: 'refs/heads/main',
                CI_PUSH_CHECKS_HEAD: head,
                CI_PUSH_CHECKS_RUN_ID: '99',
              },
            },);
            expect(run.status,).toBe(0,);
            expect(answerOf({ output: run.output, name: 'check-build-p-map-fail', },),).toBe('true',);
            expect(answerOf({ output: run.output, name: 'check-fs-id-macos-fail', },),).toBe('false',);
          },
        },),
        it({
          name: 'finds the newest pass of each check behind more replaced runs than a page or the read limit holds',
          fn: async () => {
            await using fixture = await createFixture();
            const head = fixture.commits.at(-1,) ?? '';
            const newer = fixture.commits.at(3,) ?? '';
            const older = fixture.commits.at(1,) ?? '';
            /**
             How many runs a newer push replaced between each two that finished: more than one page of a list holds and
             than a plan reads jobs for.
             */
            const replaced = RUN_LIST_PAGE_SIZE + RUNS_READ_LIMIT;
            /**
             Every run, newest first, one second apart: this run, then twice the replaced runs and a finished one.
             */
            const runs = createdNewestFirst([
              { id: 99, headSha: head, status: 'in_progress', conclusion: '', },
              ...replacedRunsOf({ count: replaced, firstId: 1_000, headSha: newer, },),
              { id: 80, headSha: newer, conclusion: 'failure', },
              ...replacedRunsOf({ count: replaced, firstId: 2_000, headSha: older, },),
              { id: 81, headSha: older, conclusion: 'success', },
            ],);
            await fixture.answer('runs.json', runsAnswerOf({ runs, },),);
            await fixture.answer('jobs-80.json', jobsAnswerOf({
              jobs: [[{ name: 'record build-logger-core ci-push-checks-task-v1', conclusion: 'success', },],],
            },),);
            // The older run also passed build-logger-core: the two lists are read as one, newest first, so the newer
            // run's pass is the one that counts.
            await fixture.answer('jobs-81.json', jobsAnswerOf({
              jobs: [[
                { name: 'record build-logger-core ci-push-checks-task-v1', conclusion: 'success', },
                { name: 'record unit-p-map ci-push-checks-task-v1', conclusion: 'success', },
              ],],
            },),);
            const run = await runPlan({
              fixture,
              environment: {
                CI_PUSH_CHECKS_EVENT: 'push',
                CI_PUSH_CHECKS_REF: 'refs/heads/main',
                CI_PUSH_CHECKS_HEAD: head,
                CI_PUSH_CHECKS_RUN_ID: '99',
              },
            },);
            expect(run.status,).toBe(0,);
            expect(answerOf({ output: run.output, name: 'check-build-logger-core-since', },),).toBe(newer,);
            expect(answerOf({ output: run.output, name: 'check-unit-p-map-since', },),).toBe(older,);
            /**
             The creation moment of the oldest run the reading reached, which the count starts at.
             */
            const oldest = runs.at(-1,)?.createdAt ?? '';
            expect(answerOf({ output: run.output, name: 'records', },),).toContain(
              `2 run(s) read, 2 of ${String(PUSH_CHECK_COUNT,)} checks hold a record`,
            );
            expect(answerOf({ output: run.output, name: 'records', },),).toContain(
              `${String(replaced + replaced,)} run(s) since ${oldest} left out unread: they did not end in success or failure`,
            );
            // No replaced run is asked for: two lists, the two finished runs' jobs, one count.
            expect(run.ghCalls.slice(0, RUN_LIST_CALLS.length,).toSorted(),).toStrictEqual(RUN_LIST_CALLS,);
            expect(run.ghCalls.slice(RUN_LIST_CALLS.length,),).toStrictEqual([
              jobsCallOf(80,),
              jobsCallOf(81,),
              countCallOf(oldest,),
            ],);
          },
        },),
        it({
          name: 'counts no finished run that lists no record step against the read limit',
          fn: async () => {
            await using fixture = await createFixture();
            const head = fixture.commits.at(-1,) ?? '';
            const newer = fixture.commits.at(3,) ?? '';
            const older = fixture.commits.at(1,) ?? '';
            await fixture.answer('runs.json', runsAnswerOf({
              runs: createdNewestFirst([
                { id: 80, headSha: newer, conclusion: 'failure', },
                { id: 81, headSha: older, },
              ],),
            },),);
            await fixture.answer('jobs-80.json', jobsAnswerOf({
              jobs: [[{ name: 'Set up job', conclusion: 'failure', },],],
            },),);
            await fixture.answer('jobs-81.json', jobsAnswerOf({
              jobs: [[{ name: 'record build-logger-core ci-push-checks-task-v1', conclusion: 'success', },],],
            },),);
            const run = await runPlan({
              fixture,
              environment: {
                CI_PUSH_CHECKS_EVENT: 'push',
                CI_PUSH_CHECKS_REF: 'refs/heads/main',
                CI_PUSH_CHECKS_HEAD: head,
                CI_PUSH_CHECKS_RUN_ID: '99',
                // The smallest limit: the jobs of one run that can hold a record.
                CI_PUSH_CHECKS_RUNS: '2',
              },
            },);
            expect(run.status,).toBe(0,);
            expect(answerOf({ output: run.output, name: 'check-build-logger-core-since', },),).toBe(older,);
            expect(answerOf({ output: run.output, name: 'records', },),).toContain(
              '1 run(s) read held no record step and did not count against the limit',
            );
          },
        },),
        it({
          name: 'keeps what one list answers when the other cannot be read, and calls the rest unreadable',
          fn: async () => {
            await using fixture = await createFixture();
            const head = fixture.commits.at(-1,) ?? '';
            const newer = fixture.commits.at(3,) ?? '';
            const older = fixture.commits.at(1,) ?? '';
            await fixture.answer('runs.json', runsAnswerOf({
              runs: createdNewestFirst([
                { id: 80, headSha: newer, conclusion: 'failure', },
                { id: 81, headSha: older, },
              ],),
            },),);
            await fixture.answer('jobs-81.json', jobsAnswerOf({
              jobs: [[{ name: 'record build-logger-core ci-push-checks-task-v1', conclusion: 'success', },],],
            },),);
            const run = await runPlan({
              fixture,
              environment: {
                CI_PUSH_CHECKS_EVENT: 'push',
                CI_PUSH_CHECKS_REF: 'refs/heads/main',
                CI_PUSH_CHECKS_HEAD: head,
                CI_PUSH_CHECKS_RUN_ID: '99',
                STAND_IN_GH_REFUSE_MATCHING: 'status=failure',
              },
            },);
            expect(run.status,).toBe(0,);
            expect(answerOf({ output: run.output, name: 'check-build-logger-core-since', },),).toBe(older,);
            expect(answerOf({ output: run.output, name: 'check-unit-p-map-fail', },),).toBe('true',);
            expect(answerOf({ output: run.output, name: 'records', },),).toContain(
              'the list of runs that ended in failure could not be read',
            );
          },
        },),
        it({
          name: 'keeps the records and says so when the runs left out cannot be counted',
          fn: async () => {
            await using fixture = await createFixture();
            const head = fixture.commits.at(-1,) ?? '';
            const older = fixture.commits.at(1,) ?? '';
            await fixture.answer('runs.json', runsAnswerOf({
              runs: createdNewestFirst([{ id: 81, headSha: older, },],),
            },),);
            await fixture.answer('jobs-81.json', jobsAnswerOf({
              jobs: [[{ name: 'record build-logger-core ci-push-checks-task-v1', conclusion: 'success', },],],
            },),);
            const run = await runPlan({
              fixture,
              environment: {
                CI_PUSH_CHECKS_EVENT: 'push',
                CI_PUSH_CHECKS_REF: 'refs/heads/main',
                CI_PUSH_CHECKS_HEAD: head,
                CI_PUSH_CHECKS_RUN_ID: '99',
                STAND_IN_GH_REFUSE_MATCHING: 'created=',
              },
            },);
            expect(run.status,).toBe(0,);
            expect(answerOf({ output: run.output, name: 'check-build-logger-core-since', },),).toBe(older,);
            expect(answerOf({ output: run.output, name: 'check-unit-p-map-fail', },),).toBe('false',);
            expect(answerOf({ output: run.output, name: 'records', },),).toContain('the runs left out could not be counted',);
          },
        },),
        it({
          name: 'prints a line in the plan log for every check saying whether it starts and why',
          fn: async () => {
            await using fixture = await createFixture();
            const head = fixture.commits.at(-1,) ?? '';
            await fixture.answer('runs.json', runsAnswerOf({ runs: [], },),);
            const run = await runPlan({
              fixture,
              environment: {
                CI_PUSH_CHECKS_EVENT: 'push',
                CI_PUSH_CHECKS_REF: 'refs/heads/main',
                CI_PUSH_CHECKS_HEAD: head,
              },
            },);
            expect(run.status,).toBe(0,);
            const lines = run.stdout.split('\n',).filter(function hasText(line: string,): boolean {
              return line.startsWith('check ',);
            },);
            expect(lines.length,).toBe(CHECK_CATALOGUE.length,);
            for (const check of CHECK_CATALOGUE) {
              expect(lines.some(function namesCheck(line: string,): boolean {
                return line.startsWith(`check ${check.id}: `,);
              },),).toBe(true,);
            }
            expect(run.stdout,).toContain('check build-logger-core: starts: no record of a passed run, so the check reads the whole tree');
            expect(run.stdout,).toContain('check semantic-bridge-macos: does not start: macOS and Windows jobs run on the daily schedule only');
          },
        },),
      ],
    },),

    //region A checkout that differs from the commit under test

    describe({
      name: 'a checkout that differs from the commit under test',
      children: [
        it({
          name: 'reads the dependency graph from the commit\'s own blobs, so a manifest changed on disk decides nothing',
          fn: async () => {
            await using fixture = await createFixture();
            /**
             The commit this push validates, which is the fixture's newest.
             */
            const head = fixture.commits.at(-1) ?? '';
            /**
             The commit just before the newest, so the range holds the runner source change and nothing a check of
             the logger reads by its own patterns.
             */
            const recorded = fixture.commits.at(-2,) ?? '';
            await fixture.answer('runs.json', runsAnswerOf({
              runs: [{ id: 71, headSha: recorded, createdAt: await fixture.committedAt(recorded,), },],
            },),);
            await fixture.answer('jobs-71.json', jobsAnswerOf({
              jobs: [[
                { name: 'record unit-logger-core ci-push-checks-task-v1', conclusion: 'success', },
              ],],
            },),);
            /**
             The logger package's manifest, rewritten on disk so the logger claims a dependency on the runner that the
             commit never declared.
             */
            const manifest = join(fixture.checkout, 'package/logger/core/package.json',);
            await writeFile(
              manifest,
              '{"name":"@monochromatic-dev/logger-core","dependencies":{"@monochromatic-dev/runner-core":"workspace:*"}}\n',
              'utf8',
            );
            /**
             What the step answered with that manifest changed on disk.
             */
            const run = await runPlan({
              fixture,
              environment: {
                CI_PUSH_CHECKS_EVENT: 'push',
                CI_PUSH_CHECKS_REF: 'refs/heads/main',
                CI_PUSH_CHECKS_HEAD: head,
                CI_PUSH_CHECKS_RUN_ID: '1',
              },
            },);
            expect(run.status,).toBe(0,);
            expect(answerOf({ output: run.output, name: 'check-unit-logger-core-since', },),).toBe(recorded,);
            expect(answerOf({ output: run.output, name: 'check-unit-logger-core-runs', },),).toBe('false',);
          },
        },),
      ],
    },),

    //endregion A checkout that differs from the commit under test

    //region A push to main

    //region A pull request, and the step's own refusals

    describe({
      name: 'a pull request',
      children: [
        it({
          name: 'compares against its merge base, reads no record at all, and starts a check whose own document changed',
          fn: async () => {
            await using fixture = await createFixture();
            /**
             The commit this pull request validates, which is the fixture's newest.
             */
            const head = fixture.commits.at(-1) ?? '';
            /**
             What the step answered for a pull request against the fixture's first commit.
             */
            const run = await runPlan({
              fixture,
              environment: {
                CI_PUSH_CHECKS_EVENT: 'pull_request',
                CI_PUSH_CHECKS_REF: 'refs/pull/1/merge',
                CI_PUSH_CHECKS_HEAD: head,
                CI_PUSH_CHECKS_BASE: fixture.commits.at(0,) ?? '',
              },
            },);
            expect(run.status,).toBe(0,);
            expect(run.ghCalls,).toStrictEqual([],);
            /**
             The merge base of the pull request's base and its head, which is the first commit itself.
             */
            const base = fixture.commits.at(0,) ?? '';
            expect(answerOf({ output: run.output, name: 'check-logger-fuzz-since', },),).toBe(base,);
            expect(answerOf({ output: run.output, name: 'check-logger-fuzz-runs', },),).toBe('true',);
            expect(answerOf({ output: run.output, name: 'check-logger-fuzz-record', },),).toBe('never',);
            expect(answerOf({ output: run.output, name: 'check-build-p-map-runs', },),).toBe('false',);
            expect(answerOf({ output: run.output, name: 'check-committed-file-drift-record', },),).toBe('never',);
          },
        },),
        it({
          name: 'leaves the output file untouched when the head is not in this checkout, and names what it refused',
          fn: async () => {
            await using fixture = await createFixture();
            /**
             What the step answered for a head this checkout does not hold.
             */
            const run = await runPlan({
              fixture,
              environment: {
                CI_PUSH_CHECKS_EVENT: 'push',
                CI_PUSH_CHECKS_REF: 'refs/heads/main',
                CI_PUSH_CHECKS_HEAD: 'd'.repeat(40,),
              },
            },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('::error::',);
            expect(run.stderr,).toContain('does not hold',);
            expect(run.output,).toBe(OUTPUT_SENTINEL,);
          },
        },),
        it({
          name: 'leaves the output file untouched when the event has no rule, and says which event it refused',
          fn: async () => {
            await using fixture = await createFixture();
            /**
             What the step answered for an event the workflow does not start on.
             */
            const run = await runPlan({
              fixture,
              environment: {
                CI_PUSH_CHECKS_EVENT: 'issue_comment',
                CI_PUSH_CHECKS_HEAD: fixture.commits.at(-1) ?? '',
              },
            },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('no rule for the issue_comment event',);
            expect(run.output,).toBe(OUTPUT_SENTINEL,);
          },
        },),
      ],
    },),

    //endregion A pull request, and the step's own refusals

    //region The record steps the workflow must spell

    describe({
      name: '--print-record-steps',
      children: [
        it({
          name: 'prints one record step name per check, in the order the check chooser writes their answers',
          fn: async () => {
            /**
             What the step printed when asked for the record steps.
             */
            const done = spawnSync(process.execPath, [PROGRAM, '--print-record-steps',], { encoding: 'utf8', },);
            expect(done.status,).toBe(0,);
            /**
             The lines it printed.
             */
            const lines = done.stdout.split('\n',)
              .filter(function hasText(line: string,): boolean {
                return line !== '';
              },);
            expect(lines.length,).toBeGreaterThan(20,);
            for (const line of lines) {
              expect(line,).toContain('\trecord ',);
            }
          },
        },),
      ],
    },),

    //endregion The record steps the workflow must spell
  ],
},);
