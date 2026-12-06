/**
 The push-checks plan run as the workflow runs it: the checked-in source, on a real Git history, with a stand-in `gh`
 answering the Actions API.

 The source is what runs here, not a built copy: the workflow starts `node package/monorepo-task/core-exec/src/
 ci-push-checks.ts` right after checkout, with no dependency installed, so the checked-in TypeScript is the artifact that
 ships. Only `gh` is a stand-in, and it answers either from a JSON file or by refusing; `git` is the real program and the
 fixture history is real, so every range the plan names is a range Git computed.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { spawnSync, type SpawnSyncReturns, } from 'node:child_process';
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

//region The program under test, and the two records its output keeps

/**
 The step under test, run as the workflow runs it.
 */
const PROGRAM = join(import.meta.dirname, 'ci-push-checks.ts',);

/**
 The sentinel a run that refuses must leave the output file with: a refusal writes no line at all.
 */
const OUTPUT_SENTINEL = 'previous=value\n';

/**
 The workflow file the plan lists its past runs under, which the plan is told instead of reading GitHub's own reference.
 */
const WORKFLOW_FILE = 'push-checks.yml';

//endregion The program under test, and the two records its output keeps

//region The stand-in `gh`

/**
 The stand-in for `gh`, and a stand-in only: it answers one `actions/workflows/.../runs` path from a JSON file, one
 `actions/runs/<id>/jobs` path from a file named after the run, and every other path by refusing. The form it answers in is
 the API's own, copied from a capture of `gh api` on this repository (see the JSON below); this file writes no claim about
 GitHub's behaviour on its own.

 Every call it is given is appended to a record file, so an arm can prove what the plan asked for and how often.
 */
const STAND_IN_GH = `#!/usr/bin/env node
import { appendFileSync, existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

const args = process.argv.slice(2);
const path = args.at(-1) ?? '';
appendFileSync(process.env.STAND_IN_GH_CALLS, path + '\\n');
const answers = process.env.STAND_IN_GH_ANSWERS;
if (process.env.STAND_IN_GH_REFUSE === 'always') process.exit(1);
const runs = /actions\\/workflows\\/[^/]+\\/runs/u;
const jobs = /actions\\/runs\\/(?<id>[0-9]+)\\/jobs/u;
if (runs.test(path)) {
  process.stdout.write(readFileSync(join(answers, 'runs.json'), 'utf8'));
  process.exit(0);
}
const job = jobs.exec(path);
if (job?.groups !== undefined) {
  const file = join(answers, 'jobs-' + job.groups.id + '.json');
  if (!existsSync(file)) process.exit(1);
  process.stdout.write(readFileSync(file, 'utf8'));
  process.exit(0);
}
process.exit(2);
`;

//endregion The stand-in `gh`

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
   The checkout the plan runs in.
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
   Writes one answer file for the stand-in `gh`.
   */
  readonly answer: (name: string, text: string) => Promise<void>;
};

/**
 One Git command in the fixture repository, run with the fixture's own environment and its own Git configuration.

 @param options - the fixture folder, the checkout, and the arguments after the program's name

 @returns what Git wrote and what it answered

 @example
 ```ts
 await git({ folder, checkout, args: ['rev-parse', 'HEAD'] });
 ```
 */
async function git({
  folder,
  checkout,
  args,
}: {
  readonly folder: string;
  readonly checkout: string;
  readonly args: readonly string[];
},): Promise<SpawnSyncReturns<string>> {
  return spawnSync('git', [...args,], {
    cwd: checkout,
    encoding: 'utf8',
    env: {
      PATH: process.env.PATH ?? '/usr/bin:/bin',
      HOME: join(folder, 'home',),
      XDG_RUNTIME_DIR: join(folder, 'runtime',),
      GIT_CONFIG_NOSYSTEM: '1',
      GIT_CONFIG_GLOBAL: join(folder, 'missing-global-config',),
      GIT_AUTHOR_NAME: 'Push-checks fixture',
      GIT_AUTHOR_EMAIL: 'fixture@example.invalid',
      GIT_COMMITTER_NAME: 'Push-checks fixture',
      GIT_COMMITTER_EMAIL: 'fixture@example.invalid',
    },
  },);
}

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
   The checkout the plan runs in.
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
  await mkdir(join(folder, 'runtime',),);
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

  await git({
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
    await git({
      folder,
      checkout,
      args: ['add', '--', commit.path,],
    },);
    /**
     The tree this commit writes, which a headless fixture can commit without the commit service.
     */
    const tree = (await git({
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
    const made = (await git({
      folder,
      checkout,
      args: ['commit-tree', tree, ...parents, '-m', commit.message,],
    },)).stdout.trim();
    await git({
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
        PATH: `${join(fixture.folder, 'stand-in',)}:${process.env.PATH ?? '/usr/bin:/bin'}`,
        HOME: join(fixture.folder, 'home',),
        XDG_RUNTIME_DIR: join(fixture.folder, 'runtime',),
        GIT_CONFIG_NOSYSTEM: '1',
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

/**
 The value one output line holds.

 @param options - the step's whole output file and the name asked for

 @returns the value after the first `=`, or an empty string when no line names it

 @example
 ```ts
 answerOf({ output, name: 'check-lint-runs' }); // 'true'
 ```
 */
function answerOf({
  output,
  name,
}: {
  readonly output: string;
  readonly name: string;
},): string {
  for (const line of output.split('\n',)) {
    if (line.startsWith(`${name}=`,)) return line.slice(name.length + 1,);
  }
  return '';
}

//endregion The fixture repository

//region The API's own answers, reduced to the fields the plan reads

/**
 One run list answer, copied from `gh api
 repos/Aquaticats/Monochromatic/actions/workflows/advisory-core.yml/runs?per_page=2` at 2026-12-06T13:57Z and reduced to
 the two fields `runsOf` reads. The reduction is this fixture's own text, not a claim about the API's shape.

 @param options - each run's identifier and head commit, newest first

 @returns the answer as `gh api` writes it

 @example
 ```ts
 runsAnswerOf({ runs: [{ id: 7, headSha: 'a'.repeat(40) }] });
 ```
 */
function runsAnswerOf({
  runs,
}: {
  readonly runs: readonly { readonly id: number; readonly headSha: string; }[];
},): string {
  return JSON.stringify({
    total_count: runs.length,
    workflow_runs: runs.map(function apiRunOf(run) {
      return {
        id: run.id,
        head_sha: run.headSha,
        head_branch: 'main',
        event: 'push',
        status: 'completed',
        conclusion: 'success',
      };
    },),
  },);
}

/**
 One run's jobs answer, in the shape the capture's `jobs` array holds and reduced to the fields `stepsOf` reads.

 @param jobs - each job's steps, as the workflow would name them

 @returns the answer as `gh api` writes it

 @example
 ```ts
 jobsAnswerOf({ jobs: [[{ name: 'record lint m', conclusion: 'success' }]] });
 ```
 */
function jobsAnswerOf({
  jobs,
}: {
  readonly jobs: readonly (readonly { readonly name: string; readonly conclusion: string; }[])[];
},): string {
  return JSON.stringify({
    total_count: jobs.length,
    jobs: jobs.map(function apiJobOf(steps, at,) {
      return {
        id: at + 1,
        name: `job ${String(at,) + 1}`,
        status: 'completed',
        conclusion: 'success',
        steps: steps.map(function apiStepOf(step, number,) {
          return {
            name: step.name,
            number: number + 1,
            status: 'completed',
            conclusion: step.conclusion,
          };
        },),
      };
    },),
  },);
}

//endregion The API's own answers, reduced to the fields the plan reads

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
                { id: 70, headSha: head, },
                { id: 71, headSha: recorded, },
              ].map(function asRun(run,) {
                return run;
              },),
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
             The calls the plan made, which name one list and two jobs reads and no more.
             */
            expect(run.ghCalls,).toStrictEqual([
              `repos/Example/Repository/actions/workflows/${WORKFLOW_FILE}/runs?branch=main&event=push&per_page=20`,
              'repos/Example/Repository/actions/runs/71/jobs?filter=latest&per_page=100',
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
            expect(answerOf({ output: run.output, name: 'check-semantic-bridge-macos-fail', },),).toBe('true',);
            expect(answerOf({ output: run.output, name: 'check-semantic-bridge-macos-runs', },),).toBe('false',);
            expect(answerOf({ output: run.output, name: 'checks-failed', },),).toContain('semantic-bridge-macos',);
            expect(answerOf({ output: run.output, name: 'records', },),).toContain('could not be looked for',);
            /**
             How many attempts one read was given, which is the retry the plan promises.
             */
            expect(run.ghCalls.length,).toBe(3,);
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
            expect(run.ghCalls.length,).toBe(1,);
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
              runs: [{ id: 71, headSha: recorded, },],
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
          name: 'prints one record step name per check, in the order the plan writes their answers',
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
