/**
 The history the record store needs: a shallow checkout, deepened to the oldest run the plan may read.

 The checkout here is made the way the workflow makes it (a depth-one clone filtered to `blob:none`, then the workflow's
 own `git fetch` of `main`, read out of `.github/workflows/push-checks.yml` and run as written), and the plan runs as the
 workflow runs it, from the checked-in source. Every commit is real and every range the plan names is a range Git
 computed; only `gh` is a stand-in.

 Push-checks run 47677233709 fired all fourteen heavy record steps, and the plan of every run before this suite printed
 "0 run(s) read", because a depth-one checkout answers `git merge-base --is-ancestor` for a commit behind its boundary
 with the same "no" it answers for a commit on another line (measured on the fixtures below).

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { spawnSync, } from 'node:child_process';
import { readFileSync, } from 'node:fs';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { fixtureGitEnvironment, } from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

import {
  answerOf,
  gitIn,
  jobsAnswerOf,
  runsAnswerOf,
  STAND_IN_GH,
} from './ci-push-checks-plan-fixture.ts';
import {
  CHECK_CATALOGUE,
  type ProgramRunner,
} from '../dist/final/node/ci-push-checks-testing.mjs';

//region The program under test, the workflow it runs in, and the file a run appends to

/**
 The step under test, run as the workflow runs it.
 */
const PROGRAM = join(import.meta.dirname, 'ci-push-checks.ts',);

/**
 The workflow whose own fetch step this suite runs against its fixture.
 */
const WORKFLOW_PATH = join(
  fileURLToPath(new URL('../../../../', import.meta.url,),),
  '.github',
  'workflows',
  'push-checks.yml',
);

/**
 The step whose command brings the history the plan measures its ranges against.
 */
const FETCH_STEP_NAME = 'Fetch the history the ranges are measured against';

/**
 The sentinel a run that refuses must leave the output file with: a refusal writes no line at all.
 */
const OUTPUT_SENTINEL = 'previous=value\n';

/**
 The workflow file the plan lists its past runs under, which the plan is told instead of reading GitHub's own reference.
 */
const WORKFLOW_FILE = 'push-checks.yml';

/**
 How long one arm may take: several Git commands, one clone and one run of the plan.

 The clone and the fetch reach no network here, so this is generous rather than tight.
 */
const ARM_TIMEOUT_MILLISECONDS = 120_000;

//endregion The program under test, the workflow it runs in, and the file a run appends to

//region A stand-in Git

/**
 One command a stand-in Git was given: the program's own name and the arguments after it.

 The program under test names its own request type in its own module, which this suite does not import by that name because
 the built seam exports another package's request type under it.
 */
type AskedCommand = {
  /**
   The program's own name.
   */
  readonly program: string;
  /**
   The arguments after the program's name.
   */
  readonly args: readonly string[];
};

/**
 One answer a stand-in Git gives: the status it ends with, and what it wrote on each stream.
 */
type ScriptedAnswer = {
  /**
   The status the command ends with.
   */
  readonly code: number;
  /**
   What the command writes to its standard output, or nothing when it writes none.
   */
  readonly stdout?: string;
  /**
   What the command writes to its standard error, or nothing when it writes none.
   */
  readonly stderr?: string;
};

/**
 A stand-in `git` that answers each command from a script, in the order the commands arrive.

 A stand-in and only a stand-in: it says nothing about Git's own behaviour. Every arm states the answers it wants, which is
 how a case pins what the deepening and the ancestry read ask for without needing a repository.

 @param answers - every answer scripted for each command's own word, in the order that command is asked

 @param asked - the list every command is recorded in

 @returns the runner a case hands the program under test

 @example
 ```ts
 scriptedGit({ answers: { fetch: [{ code: 0 }] }, asked: [] });
 ```
 */
function scriptedGit({
  answers,
  asked,
}: {
  readonly answers: Readonly<Record<string, readonly ScriptedAnswer[]>>;
  readonly asked: AskedCommand[];
},): ProgramRunner {
  /**
   How many answers each command has already given, so a command asked twice can answer differently.
   */
  const given = new Map<string, number>();
  return async function answer(request: AskedCommand,) {
    asked.push(request,);
    /**
     The command's own word, which is the key its answers are scripted under.
     */
    const command = request.args[0] ?? '';
    /**
     Every answer scripted for this command.
     */
    const scripted = answers[command] ?? [];
    /**
     How many answers this command has already given.
     */
    const at = given.get(command,) ?? 0;
    given.set(command, at + 1,);
    /**
     The answer this call gets, which is the last one scripted once the script runs out.
     */
    const script = scripted[Math.min(at, scripted.length - 1,)];
    if (script === undefined) {
      return {
        code: 2,
        stdout: '',
        stderr: `unscripted ${request.program} ${request.args.join(' ',)}`,
      };
    }
    return {
      code: script.code,
      stdout: script.stdout ?? '',
      stderr: script.stderr ?? '',
    };
  };
}

//endregion A stand-in Git

//region The workflow's own fetch step

/**
 The arguments of the step that fetches the history, taken from the workflow file itself.

 The step is one `run:` line of one command with no quote in it, which is what the repository's shell rules ask of a
 workflow step; a line that stops being one command fails here instead of quietly running something else.

 @returns the arguments after `git`

 @throws {@link Error} when the workflow no longer holds that step as one unquoted command

 @example
 ```ts
 fetchArguments(); // ['fetch', '--no-tags', '--prune', 'origin', '+refs/heads/main:refs/remotes/origin/main']
 ```
 */
function fetchArguments(): readonly string[] {
  /**
   Every line of the workflow file.
   */
  const lines = readFileSync(WORKFLOW_PATH, 'utf8',).split('\n',);
  /**
   Where the fetch step's own name stands.
   */
  const nameAt = lines.findIndex(function namesFetchStep(line: string,): boolean {
    return line.trim() === `- name: ${FETCH_STEP_NAME}`;
  },);
  if (nameAt === (-1)) throw new Error(`push-checks.yml no longer holds the step named "${FETCH_STEP_NAME}"`,);
  /**
   The step's own command, which is the first `run:` line below its name.
   */
  const runAt = lines.findIndex(function runsFetchStep(line: string, at: number,): boolean {
    return (at > nameAt) && line.trim()
      .startsWith('run:',);
  },);
  if (runAt === (-1)) throw new Error(`the step "${FETCH_STEP_NAME}" runs no command`,);
  /**
   The command, as the step writes it.
   */
  const command = lines[runAt]
    ?.trim()
    .slice('run:'.length,)
    .trim()
    ?? '';
  if ((command.includes('"',)) || (command.includes('\'',))) {
    throw new Error(`the step "${FETCH_STEP_NAME}" is quoted, so this fixture cannot run it as one command: ${command}`,);
  }
  /**
   The command's own words, which are its program and its arguments.
   */
  const words = command.split(' ',)
    .filter(function hasText(word: string,): boolean {
      return word !== '';
    },);
  if ((words[0] !== 'git') || (words.length < 2)) {
    throw new Error(`the step "${FETCH_STEP_NAME}" is not one Git command: ${command}`,);
  }
  return words.slice(1,);
}

//endregion The workflow's own fetch step

//region The shallow fixture

/**
 One commit of a fixture's history: the file it writes, its text, and its own committer date.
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
  /**
   The commit's own committer date, which is what `git fetch --shallow-since` cuts the history by.
   */
  readonly committedAt: string;
};

/**
 A source repository, the depth-one clone of it the plan runs in, and the two stand-in pieces a run reads.
 */
type Fixture = AsyncDisposable & {
  /**
   The fixture's own folder, under the harness scratch root.
   */
  readonly folder: string;
  /**
   The checkout the plan runs in, which is the depth-one clone.
   */
  readonly checkout: string;
  /**
   Every commit the source repository made, newest last.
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
 Creates one source repository with dated commits, clones it the way the workflow does, and runs the workflow's own fetch
 step in the clone.

 @param commits - the commits to make, in the order they are made

 @returns the fixture; declare it with `await using`

 @example
 ```ts
 await using fixture = await createFixture({ commits: FIRST_COMMITS });
 ```
 */
async function createFixture({
  commits,
}: {
  readonly commits: readonly FixtureCommit[];
},): Promise<Fixture> {
  /**
   The fixture's own folder, under the harness scratch root and never the system temporary directory.
   */
  const folder = await mkdtemp(join(scratchRoot(), 'ci-push-checks-history-',),);
  await chmod(folder, 0o700,);
  /**
   The repository the clone reads, which stands for GitHub's copy of `main`.
   */
  const source = join(folder, 'source',);
  /**
   The depth-one clone the plan runs in.
   */
  const checkout = join(folder, 'checkout',);
  /**
   The folder the stand-in `gh` lives in, which goes first on `PATH`.
   */
  const standIn = join(folder, 'stand-in',);
  /**
   The folder the stand-in `gh` reads its answers from.
   */
  const answers = join(folder, 'answers',);
  await mkdir(source,);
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
    checkout: source,
    args: [
      'init',
      '--quiet',
      '--initial-branch=main',
      '.',
    ],
  },);
  /**
   The server-side option a `--filter=blob:none` clone needs, which GitHub always allows and a local repository does not
   until it is told to.
   */
  await gitIn({
    folder,
    checkout: source,
    args: [
      'config',
      'uploadpack.allowFilter',
      'true',
    ],
  },);
  /**
   Every commit the source made, newest last.
   */
  const made: string[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- each commit is made from the tree of the one before it, so the history has to be built in order. */
  for (const commit of commits) {
    await mkdir(
      join(source, commit.path, '..',),
      { recursive: true, },
    );
    await writeFile(join(source, commit.path,), commit.text,);
    await gitIn({
      folder,
      checkout: source,
      args: [
        'add',
        '--',
        commit.path,
      ],
    },);
    /**
     The tree this commit writes.
     */
    const tree = (await gitIn({
      folder,
      checkout: source,
      args: ['write-tree',],
    },)).stdout.trim();
    /**
     What the commit's parent is, which is the previous commit once there is one.
     */
    const parents = made.length === 0 ? [] : ['-p', made.at(-1) ?? '',];
    /**
     The commit itself, made with its own date so `--shallow-since` has a real history to cut.
     */
    const written = (await gitIn({
      folder,
      checkout: source,
      args: [
        'commit-tree',
        tree,
        ...parents,
        '-m',
        commit.message,
      ],
      environment: {
        GIT_AUTHOR_DATE: commit.committedAt,
        GIT_COMMITTER_DATE: commit.committedAt,
      },
    },)).stdout.trim();
    await gitIn({
      folder,
      checkout: source,
      args: [
        'update-ref',
        'refs/heads/main',
        written,
      ],
    },);
    made.push(written,);
  }
  /* oxlint-enable eslint/no-await-in-loop */

  await gitIn({
    folder,
    checkout: folder,
    args: [
      'clone',
      '--quiet',
      '--depth=1',
      '--filter=blob:none',
      `file://${source}`,
      checkout,
    ],
  },);
  await gitIn({
    folder,
    checkout,
    args: fetchArguments(),
  },);

  return {
    folder,
    checkout,
    commits: made,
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

//endregion The shallow fixture

//region One run of the plan, and the answers it wrote

/**
 One run of the plan, as a workflow step would start it.

 @param options - the fixture and the environment the step's own words set

 @returns its status, its streams, and what it wrote to the output file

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

//endregion One run of the plan, and the answers it wrote

//region The daily run's fixture

/**
 How long before now the previous daily run of the daily arms started, which is more than a day ago.
 */
const PREVIOUS_RUN_HOURS_AGO = 29;

/**
 The identifier the daily arms give their own run.
 */
const OWN_RUN_ID = 99;

/**
 How many characters of a commit the records line names.
 */
const SHORT_COMMIT_LENGTH = 7;

/**
 The milliseconds of one hour.
 */
const HOUR_MILLISECONDS = 3_600_000;

/**
 The moment some hours before now, as the API and Git write a moment.

 @param hours - how long ago

 @returns the moment as ISO 8601

 @example
 ```ts
 hoursAgo(29);
 ```
 */
function hoursAgo(hours: number,): string {
  return new Date(Date.now() - (hours * HOUR_MILLISECONDS),).toISOString();
}

/**
 The history of the daily arms: a package the fs-id checks read, the commit the previous daily run validated, and a
 change to that package which landed after that run started and more than a day ago.

 @returns the commits, oldest first

 @example
 ```ts
 dailyCommits();
 ```
 */
function dailyCommits(): readonly FixtureCommit[] {
  return [
    {
      message: 'the package one host-evidence check reads',
      path: 'package/fs-id/core/package.json',
      text: '{"name":"@monochromatic-dev/fs-id-core","dependencies":{}}\n',
      committedAt: hoursAgo(PREVIOUS_RUN_HOURS_AGO + HOURS_BEFORE_THE_PREVIOUS_RUN * 2,),
    },
    {
      message: 'the commit the previous daily run validated',
      path: 'doc/plan/one.md',
      text: '# one\n',
      committedAt: hoursAgo(PREVIOUS_RUN_HOURS_AGO + HOURS_BEFORE_THE_PREVIOUS_RUN,),
    },
    {
      message: 'a change after the previous daily run, more than a day ago',
      path: 'package/fs-id/core/src/fd.ts',
      text: 'export const fd = 1;\n',
      committedAt: hoursAgo(PREVIOUS_RUN_HOURS_AGO - HOURS_BEFORE_THE_PREVIOUS_RUN,),
    },
  ];
}

/**
 How many hours separate the previous daily run from the commit on each side of it.
 */
const HOURS_BEFORE_THE_PREVIOUS_RUN = 1;

/**
 One daily run of the plan.

 @param fixture - the fixture whose clone the plan runs in

 @param head - the commit the run validates

 @param environment - any variables the arm adds

 @returns what the step answered

 @example
 ```ts
 await runDaily({ fixture, head });
 ```
 */
async function runDaily({
  fixture,
  head,
  environment = {},
}: {
  readonly fixture: Fixture;
  readonly head: string;
  readonly environment?: Readonly<Record<string, string>>;
},) {
  return await runPlan({
    fixture,
    environment: {
      CI_PUSH_CHECKS_EVENT: 'schedule',
      CI_PUSH_CHECKS_REF: 'refs/heads/main',
      CI_PUSH_CHECKS_HEAD: head,
      CI_PUSH_CHECKS_RUN_ID: String(OWN_RUN_ID,),
      ...environment,
    },
  },);
}

//endregion The daily run's fixture

await describe({
  name: '',
  children: [
    //region A record behind the depth of the checkout

    describe({
      name: 'a push whose record sits behind the checkout\'s depth',
      children: [
        it({
          name: 'deepens the clone to the oldest run it may read, finds that run\'s record, and skips no run',
          timeout: ARM_TIMEOUT_MILLISECONDS,
          fn: async () => {
            await using fixture = await createFixture({ commits: [
              {
                message: 'the package one check reads',
                path: 'package/logger/core/package.json',
                text: '{"name":"@monochromatic-dev/logger-core","dependencies":{}}\n',
                committedAt: '2026-12-06T09:00:00Z',
              },
              {
                message: 'a document',
                path: 'doc/plan/one.md',
                text: '# one\n',
                committedAt: '2026-12-06T10:00:00Z',
              },
              {
                message: 'the commit this push validates',
                path: 'doc/plan/two.md',
                text: '# two\n',
                committedAt: '2026-12-06T11:00:00Z',
              },
            ],},);
            /**
             The commit this push validates, which is the clone's own depth-one head.
             */
            const head = fixture.commits.at(-1,) ?? '';
            /**
             The commit an older run recorded, which the depth-one clone does not hold.
             */
            const recorded = fixture.commits.at(0,) ?? '';
            await fixture.answer('runs.json', runsAnswerOf({ runs: [
              { id: 70, headSha: head, createdAt: '2026-12-06T11:00:05Z', },
              { id: 71, headSha: recorded, createdAt: '2026-12-06T09:00:05Z', },
            ], },),);
            await fixture.answer('jobs-70.json', jobsAnswerOf({ jobs: [[],], },),);
            await fixture.answer('jobs-71.json', jobsAnswerOf({ jobs: [[
              { name: 'record build-logger-core ci-push-checks-task-v1', conclusion: 'success', },
              { name: 'record unit-logger-core ci-push-checks-task-v1', conclusion: 'success', },
            ],], },),);
            /**
             What the step answered for a push whose only earlier run recorded at the oldest commit.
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
            expect(run.stderr.includes('::error::',),).toBe(false,);
            expect(run.status,).toBe(0,);
            /**
             What the clone's history holds after the plan deepened it.
             */
            const held = await gitIn({
              folder: fixture.folder,
              checkout: fixture.checkout,
              args: ['rev-list', '--count', 'HEAD',],
            },);
            expect(held.stdout.trim(),).toBe('3',);
            expect(answerOf({ output: run.output, name: 'records', },),).toBe(
              `1 run(s) read, 2 of ${String(CHECK_CATALOGUE.length,)} checks hold a record; the checkout was deepened to commits since `
                + '2026-12-05T09:00:05.000Z',
            );
            expect(answerOf({ output: run.output, name: 'check-build-logger-core-since', },),).toBe(recorded,);
            expect(answerOf({ output: run.output, name: 'check-build-logger-core-runs', },),).toBe('false',);
            expect(answerOf({ output: run.output, name: 'check-build-logger-core-record', },),).toBe('always',);
            expect(answerOf({ output: run.output, name: 'check-unit-logger-core-since', },),).toBe(recorded,);
            expect(answerOf({ output: run.output, name: 'check-unit-logger-core-runs', },),).toBe('false',);
            expect(answerOf({ output: run.output, name: 'check-logger-fuzz-since', },),).toBe('whole-tree',);
            expect(run.ghCalls,).toStrictEqual([
              `repos/Example/Repository/actions/workflows/${WORKFLOW_FILE}/runs?branch=main&event=push&per_page=100`,
              'repos/Example/Repository/actions/runs/71/jobs?filter=latest&per_page=100',
            ],);
          },
        },),
      ],
    },),

    //endregion A record behind the depth of the checkout

    //region A carried pass older than the run window

    describe({
      name: 'a carried pass older than the run window',
      children: [
        it({
          name: 'deepens the clone to the carried pass\'s own moment, accepts its ancestor, and skips the unchanged check',
          timeout: ARM_TIMEOUT_MILLISECONDS,
          fn: async () => {
            await using fixture = await createFixture({ commits: [
              {
                message: 'the package one check reads',
                path: 'package/logger/core/package.json',
                text: '{"name":"@monochromatic-dev/logger-core","dependencies":{}}\n',
                committedAt: '2026-10-01T00:00:00Z',
              },
              {
                message: 'a document',
                path: 'doc/plan/one.md',
                text: '# one\n',
                committedAt: '2026-12-06T09:00:00Z',
              },
              {
                message: 'the commit this push validates',
                path: 'doc/plan/two.md',
                text: '# two\n',
                committedAt: '2026-12-06T11:00:00Z',
              },
            ],},);
            const head = fixture.commits.at(-1,) ?? '';
            const old = fixture.commits.at(0,) ?? '';
            const passedAt = Math.floor(Date.parse('2026-10-01T00:00:05Z') / 1_000,);
            await fixture.answer('runs.json', runsAnswerOf({ runs: [
              { id: 70, headSha: head, createdAt: '2026-12-06T11:00:05Z', },
            ], },),);
            await fixture.answer('jobs-70.json', jobsAnswerOf({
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
            const held = await gitIn({
              folder: fixture.folder,
              checkout: fixture.checkout,
              args: ['rev-list', '--count', 'HEAD',],
            },);
            expect(held.stdout.trim(),).toBe('3',);
            expect(answerOf({ output: run.output, name: 'records', },),).toContain('the checkout was deepened to commits since 2026-09-30T00:00:05.000Z');
            expect(answerOf({ output: run.output, name: 'check-build-logger-core-since', },),).toBe(old,);
            expect(answerOf({ output: run.output, name: 'check-build-logger-core-runs', },),).toBe('false',);
            expect(run.ghCalls,).toStrictEqual([
              `repos/Example/Repository/actions/workflows/${WORKFLOW_FILE}/runs?branch=main&event=push&per_page=100`,
              'repos/Example/Repository/actions/runs/70/jobs?filter=latest&per_page=100',
            ],);
          },
        },),
      ],
    },),

    //endregion A carried pass older than the run window

    //region A check two earlier runs recorded

    describe({
      name: 'a check two earlier runs recorded',
      children: [
        it({
          name: 'starts at the newer pass, and takes the older run only for the check the newer one left out',
          timeout: ARM_TIMEOUT_MILLISECONDS,
          fn: async () => {
            await using fixture = await createFixture({ commits: [
              {
                message: 'the package both checks read',
                path: 'package/logger/core/package.json',
                text: '{"name":"@monochromatic-dev/logger-core","dependencies":{}}\n',
                committedAt: '2026-12-06T09:00:00Z',
              },
              {
                message: 'a change to that package',
                path: 'package/logger/core/package.json',
                text: '{"name":"@monochromatic-dev/logger-core","version":"1.0.0","dependencies":{}}\n',
                committedAt: '2026-12-06T10:00:00Z',
              },
              {
                message: 'the commit this push validates',
                path: 'doc/plan/two.md',
                text: '# two\n',
                committedAt: '2026-12-06T11:00:00Z',
              },
            ],},);
            /**
             The commit this push validates, the commit both checks passed at first, and the one only the build passed at since.
             */
            const [older = '', newer = '', head = '',] = fixture.commits;
            await fixture.answer('runs.json', runsAnswerOf({ runs: [
              { id: 80, headSha: head, createdAt: '2026-12-06T11:00:05Z', },
              { id: 81, headSha: newer, createdAt: '2026-12-06T10:00:05Z', },
              { id: 82, headSha: older, createdAt: '2026-12-06T09:00:05Z', },
            ], },),);
            await fixture.answer('jobs-80.json', jobsAnswerOf({ jobs: [[],], },),);
            await fixture.answer('jobs-81.json', jobsAnswerOf({ jobs: [[
              { name: 'record build-logger-core ci-push-checks-task-v1', conclusion: 'success', },
            ],], },),);
            await fixture.answer('jobs-82.json', jobsAnswerOf({ jobs: [[
              { name: 'record build-logger-core ci-push-checks-task-v1', conclusion: 'success', },
              { name: 'record unit-logger-core ci-push-checks-task-v1', conclusion: 'success', },
            ],], },),);
            /**
             What the step answered for a push behind two runs that both recorded the build.
             */
            const run = await runPlan({
              fixture,
              environment: {
                CI_PUSH_CHECKS_EVENT: 'push',
                CI_PUSH_CHECKS_REF: 'refs/heads/main',
                CI_PUSH_CHECKS_HEAD: head,
                CI_PUSH_CHECKS_RUN_ID: '80',
              },
            },);
            expect(run.status,).toBe(0,);
            expect(answerOf({ output: run.output, name: 'check-build-logger-core-since', },),).toBe(newer,);
            expect(answerOf({ output: run.output, name: 'check-build-logger-core-runs', },),).toBe('false',);
            expect(answerOf({ output: run.output, name: 'check-unit-logger-core-since', },),).toBe(older,);
            expect(answerOf({ output: run.output, name: 'check-unit-logger-core-runs', },),).toBe('true',);
          },
        },),
      ],
    },),

    //endregion A check two earlier runs recorded

    //region A run whose head the deepened history cannot reach

    describe({
      name: 'a run whose head the deepened history cannot reach',
      children: [
        it({
          name: 'names that run as skipped in the record line and reads the check\'s whole tree',
          timeout: ARM_TIMEOUT_MILLISECONDS,
          fn: async () => {
            await using fixture = await createFixture({ commits: [
              {
                message: 'a commit made long before the run that pushed it',
                path: 'package/logger/core/package.json',
                text: '{"name":"@monochromatic-dev/logger-core","dependencies":{}}\n',
                committedAt: '2026-10-01T00:00:00Z',
              },
              {
                message: 'the commit this push validates',
                path: 'doc/plan/one.md',
                text: '# one\n',
                committedAt: '2026-12-06T11:00:00Z',
              },
            ],},);
            /**
             The commit this push validates.
             */
            const head = fixture.commits.at(-1,) ?? '';
            /**
             The commit an older run recorded, whose date is a month behind the run that pushed it.
             */
            const recorded = fixture.commits.at(0,) ?? '';
            await fixture.answer('runs.json', runsAnswerOf({ runs: [
              { id: 70, headSha: head, createdAt: '2026-12-06T11:00:06Z', },
              { id: 71, headSha: recorded, createdAt: '2026-12-06T11:00:05Z', },
            ], },),);
            await fixture.answer('jobs-70.json', jobsAnswerOf({ jobs: [[],], },),);
            await fixture.answer('jobs-71.json', jobsAnswerOf({ jobs: [[
              { name: 'record build-logger-core ci-push-checks-task-v1', conclusion: 'success', },
            ],], },),);
            /**
             What the step answered for a push whose earlier run recorded at that commit.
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
            expect(run.stderr.includes('::error::',),).toBe(false,);
            expect(run.status,).toBe(0,);
            expect(answerOf({ output: run.output, name: 'records', },),).toBe(
              `0 run(s) read, 0 of ${String(CHECK_CATALOGUE.length,)} checks hold a record; the checkout was deepened to commits since `
                + '2026-12-05T11:00:05.000Z, 1 run(s) skipped: head not in the fetched history',
            );
            expect(answerOf({ output: run.output, name: 'check-build-logger-core-since', },),).toBe('whole-tree',);
            expect(answerOf({ output: run.output, name: 'check-build-logger-core-runs', },),).toBe('true',);
            /**
             What the clone's history holds, which is the head alone: the deepening reached the window's own edge and
             not one commit behind it.
             */
            const held = await gitIn({
              folder: fixture.folder,
              checkout: fixture.checkout,
              args: ['rev-list', '--count', 'HEAD',],
            },);
            expect(held.stdout.trim(),).toBe('1',);
          },
        },),
      ],
    },),

    //endregion A run whose head the deepened history cannot reach

    //region The daily run

    describe({
      name: 'the daily run',
      children: [
        it({
          name: 'starts a macOS job for a change that landed after the previous daily run and more than a day ago',
          timeout: ARM_TIMEOUT_MILLISECONDS,
          fn: async () => {
            await using fixture = await createFixture({ commits: dailyCommits(), },);
            /**
             The commit the previous daily run validated, and the change that landed after it.
             */
            const [
              ,
              previousHead = '',
              head = '',
            ] = fixture.commits;
            await fixture.answer('runs.json', runsAnswerOf({
              runs: [
                {
                  id: 7,
                  headSha: previousHead,
                  createdAt: hoursAgo(PREVIOUS_RUN_HOURS_AGO,),
                  conclusion: 'failure',
                },
              ],
            },),);
            /**
             What the step answered for this daily run.
             */
            const run = await runDaily({
              fixture,
              head,
            },);
            expect(run.stderr.includes('::error::',),).toBe(false,);
            expect(run.status,).toBe(0,);
            // The change a window counted back from the clock loses.
            expect(answerOf({ output: run.output, name: 'check-fs-id-macos-runs', },),).toBe('true',);
            expect(run.ghCalls,).toStrictEqual([
              'repos/Example/Repository/actions/workflows/push-checks.yml/runs?branch=main&event=schedule&status=completed&per_page=20',
            ],);
            expect(answerOf({ output: run.output, name: 'records', },),).toContain(
              `compares against ${previousHead.slice(0, SHORT_COMMIT_LENGTH,)}`,
            );
            expect(answerOf({ output: run.output, name: 'check-fs-id-macos-since', },),).toBe(previousHead,);
            expect(answerOf({ output: run.output, name: 'check-semantic-bridge-macos-since', },),).toBe(previousHead,);
            expect(answerOf({ output: run.output, name: 'check-semantic-bridge-macos-runs', },),).toBe('false',);
          },
        },),
        it({
          name: 'passes over this run and a cancelled daily run',
          timeout: ARM_TIMEOUT_MILLISECONDS,
          fn: async () => {
            await using fixture = await createFixture({ commits: dailyCommits(), },);
            /**
             The commit the last finished daily run validated, and the head two later runs were started for.
             */
            const [
              ,
              previousHead = '',
              head = '',
            ] = fixture.commits;
            await fixture.answer('runs.json', runsAnswerOf({
              runs: [
                {
                  id: OWN_RUN_ID,
                  headSha: head,
                  createdAt: hoursAgo(0,),
                },
                {
                  id: 8,
                  headSha: head,
                  createdAt: hoursAgo(1,),
                  conclusion: 'cancelled',
                },
                {
                  id: 7,
                  headSha: previousHead,
                  createdAt: hoursAgo(PREVIOUS_RUN_HOURS_AGO,),
                },
              ],
            },),);
            /**
             What the step answered for this daily run.
             */
            const run = await runDaily({
              fixture,
              head,
            },);
            expect(run.status,).toBe(0,);
            expect(answerOf({ output: run.output, name: 'check-fs-id-macos-since', },),).toBe(previousHead,);
            expect(answerOf({ output: run.output, name: 'check-fs-id-macos-runs', },),).toBe('true',);
          },
        },),
        it({
          name: 'starts no macOS job when nothing landed after the previous daily run',
          timeout: ARM_TIMEOUT_MILLISECONDS,
          fn: async () => {
            await using fixture = await createFixture({ commits: dailyCommits(), },);
            /**
             The commit both this run and the one before it validate.
             */
            const head = fixture.commits.at(-1,) ?? '';
            await fixture.answer('runs.json', runsAnswerOf({
              runs: [
                {
                  id: 7,
                  headSha: head,
                  createdAt: hoursAgo(PREVIOUS_RUN_HOURS_AGO,),
                },
              ],
            },),);
            /**
             What the step answered for this daily run.
             */
            const run = await runDaily({
              fixture,
              head,
            },);
            expect(run.status,).toBe(0,);
            expect(answerOf({ output: run.output, name: 'check-fs-id-macos-runs', },),).toBe('false',);
          },
        },),
        it({
          name: 'reads the whole tree when no daily run came before it',
          timeout: ARM_TIMEOUT_MILLISECONDS,
          fn: async () => {
            await using fixture = await createFixture({ commits: dailyCommits(), },);
            await fixture.answer('runs.json', runsAnswerOf({ runs: [], },),);
            /**
             What the step answered for the first daily run.
             */
            const run = await runDaily({
              fixture,
              head: fixture.commits.at(-1,) ?? '',
            },);
            expect(run.status,).toBe(0,);
            expect(answerOf({ output: run.output, name: 'check-fs-id-macos-since', },),).toBe('whole-tree',);
            expect(answerOf({ output: run.output, name: 'check-fs-id-macos-runs', },),).toBe('true',);
            expect(answerOf({ output: run.output, name: 'check-semantic-bridge-macos-runs', },),).toBe('true',);
          },
        },),
        it({
          name: 'reads the whole tree and says why when the earlier daily runs cannot be read',
          timeout: ARM_TIMEOUT_MILLISECONDS,
          fn: async () => {
            await using fixture = await createFixture({ commits: dailyCommits(), },);
            /**
             What the step answered when every read was refused.
             */
            const run = await runDaily({
              fixture,
              head: fixture.commits.at(-1,) ?? '',
              environment: { STAND_IN_GH_REFUSE: 'always', },
            },);
            expect(run.status,).toBe(0,);
            expect(answerOf({ output: run.output, name: 'records', },),).toContain(
              'the earlier daily runs could not be read, so every check reads the whole tree',
            );
            expect(answerOf({ output: run.output, name: 'check-fs-id-macos-runs', },),).toBe('true',);
          },
        },),
      ],
    },),

    //endregion The daily run

    //region What one written answer says the deepening asked Git

    describe({
      name: 'deepenHistoryTo',
      children: [
        it({
          name: 'fetches the one ref the store reads, back to a day before the oldest run it is given',
          fn: async () => {
            /**
             The deepening under test, from the built seam every case in this region reads.
             */
            const { deepenHistoryTo, } = await import('../dist/final/node/ci-push-checks-testing.mjs',);
            /**
             Every command the deepening ran.
             */
            const asked: AskedCommand[] = [];
            /**
             What the deepening left.
             */
            const deepening = await deepenHistoryTo({
              runner: scriptedGit({
                asked,
                answers: {
                  'rev-parse': [{ code: 0, stdout: 'true\n', }, { code: 0, stdout: 'false\n', },],
                  fetch: [{ code: 0, },],
                },
              },),
              moment: new Date('2026-12-06T09:00:05Z',),
            },);
            expect(asked,).toStrictEqual([
              {
                program: 'git',
                args: ['rev-parse', '--is-shallow-repository',],
              },
              {
                program: 'git',
                args: [
                  'fetch',
                  '--no-tags',
                  '--prune',
                  '--shallow-since=2026-12-05T09:00:05.000Z',
                  'origin',
                  '+refs/heads/main:refs/remotes/origin/main',
                ],
              },
              {
                program: 'git',
                args: ['rev-parse', '--is-shallow-repository',],
              },
            ],);
            expect(deepening,).toStrictEqual({
              detail: 'the checkout was deepened to commits since 2026-12-05T09:00:05.000Z',
              cut: new Date('2026-12-05T09:00:05.000Z',),
              shallow: false,
            },);
          },
        },),
        it({
          name: 'leaves a checkout that holds the whole history alone, and fetches nothing at all',
          fn: async () => {
            /**
             The deepening under test.
             */
            const { deepenHistoryTo, } = await import('../dist/final/node/ci-push-checks-testing.mjs',);
            /**
             Every command the deepening ran.
             */
            const asked: AskedCommand[] = [];
            /**
             What the deepening left.
             */
            const deepening = await deepenHistoryTo({
              runner: scriptedGit({
                asked,
                answers: { 'rev-parse': [{ code: 0, stdout: 'false\n', },], },
              },),
              moment: new Date('2026-12-06T09:00:05Z',),
            },);
            expect(asked,).toStrictEqual([{
              program: 'git',
              args: ['rev-parse', '--is-shallow-repository',],
            },],);
            expect(deepening.detail,).toBe('the checkout holds the whole history',);
            expect(deepening.shallow,).toBe(false,);
          },
        },),
        it({
          name: 'names the cut it could not reach when Git refuses the fetch, and reads the depth it left behind',
          fn: async () => {
            /**
             The deepening under test.
             */
            const { deepenHistoryTo, } = await import('../dist/final/node/ci-push-checks-testing.mjs',);
            /**
             Every command the deepening ran.
             */
            const asked: AskedCommand[] = [];
            /**
             What the deepening left when the fetch was refused.
             */
            const deepening = await deepenHistoryTo({
              runner: scriptedGit({
                asked,
                answers: {
                  'rev-parse': [{ code: 0, stdout: 'true\n', },],
                  fetch: [{ code: 128, stderr: 'fatal: could not read from remote repository\n', },],
                },
              },),
              moment: new Date('2026-12-06T09:00:05Z',),
            },);
            expect(asked.length,).toBe(3,);
            expect(deepening.detail,).toBe(
              'the history could not be deepened to commits since 2026-12-05T09:00:05.000Z: '
                + 'fatal: could not read from remote repository',
            );
            expect(deepening.shallow,).toBe(true,);
          },
        },),
      ],
    },),

    describe({
      name: 'ancestryOf',
      children: [
        it({
          name: 'answers this head itself as an ancestor without asking Git',
          fn: async () => {
            /**
             The read under test.
             */
            const { ancestryOf, NOTHING_FOUND, present, } = await import('../dist/final/node/ci-push-checks-testing.mjs',);
            /**
             Every command the read ran.
             */
            const asked: AskedCommand[] = [];
            expect(await ancestryOf({
              runner: scriptedGit({
                asked,
                answers: {},
              },),
              head: 'f'.repeat(40,),
              candidate: 'f'.repeat(40,),
              deepening: present({
                detail: '',
                cut: new Date('2026-12-05T09:00:05.000Z',),
                shallow: true,
              },),
            },),).toBe('ancestor',);
            expect(asked,).toStrictEqual([],);
          },
        },),
        it({
          name: 'answers a commit Git reaches from this head as an ancestor',
          fn: async () => {
            /**
             The read under test.
             */
            const { ancestryOf, NOTHING_FOUND, present, } = await import('../dist/final/node/ci-push-checks-testing.mjs',);
            expect(await ancestryOf({
              runner: scriptedGit({
                asked: [],
                answers: { 'merge-base': [{ code: 0, },], },
              },),
              head: 'f'.repeat(40,),
              candidate: 'a'.repeat(40,),
              deepening: NOTHING_FOUND,
            },),).toBe('ancestor',);
          },
        },),
        it({
          name: 'answers a commit of a full checkout that this head does not descend from as elsewhere',
          fn: async () => {
            /**
             The read under test.
             */
            const { ancestryOf, NOTHING_FOUND, present, } = await import('../dist/final/node/ci-push-checks-testing.mjs',);
            /**
             Every command the read ran.
             */
            const asked: AskedCommand[] = [];
            expect(await ancestryOf({
              runner: scriptedGit({
                asked,
                answers: { 'merge-base': [{ code: 1, },], },
              },),
              head: 'f'.repeat(40,),
              candidate: 'a'.repeat(40,),
              deepening: present({
                detail: '',
                cut: new Date('2026-12-05T09:00:05.000Z',),
                shallow: false,
              },),
            },),).toBe('elsewhere',);
            expect(asked.length,).toBe(1,);
          },
        },),
        it({
          name: 'answers a commit older than the cut as missing, which a shallow checkout cannot reach',
          fn: async () => {
            /**
             The read under test.
             */
            const { ancestryOf, NOTHING_FOUND, present, } = await import('../dist/final/node/ci-push-checks-testing.mjs',);
            expect(await ancestryOf({
              runner: scriptedGit({
                asked: [],
                answers: {
                  'merge-base': [{ code: 1, },],
                  log: [{ code: 0, stdout: '2026-10-01T00:00:00+00:00\n', },],
                },
              },),
              head: 'f'.repeat(40,),
              candidate: 'a'.repeat(40,),
              deepening: present({
                detail: '',
                cut: new Date('2026-12-05T09:00:05.000Z',),
                shallow: true,
              },),
            },),).toBe('missing',);
          },
        },),
        it({
          name: 'answers a commit newer than the cut as elsewhere, which the fetched history reaches',
          fn: async () => {
            /**
             The read under test.
             */
            const { ancestryOf, NOTHING_FOUND, present, } = await import('../dist/final/node/ci-push-checks-testing.mjs',);
            expect(await ancestryOf({
              runner: scriptedGit({
                asked: [],
                answers: {
                  'merge-base': [{ code: 1, },],
                  log: [{ code: 0, stdout: '2026-12-06T09:00:00+00:00\n', },],
                },
              },),
              head: 'f'.repeat(40,),
              candidate: 'a'.repeat(40,),
              deepening: present({
                detail: '',
                cut: new Date('2026-12-05T09:00:05.000Z',),
                shallow: true,
              },),
            },),).toBe('elsewhere',);
          },
        },),
        it({
          name: 'answers a commit whose own date cannot be read as missing on a shallow checkout',
          fn: async () => {
            /**
             The read under test.
             */
            const { ancestryOf, NOTHING_FOUND, present, } = await import('../dist/final/node/ci-push-checks-testing.mjs',);
            expect(await ancestryOf({
              runner: scriptedGit({
                asked: [],
                answers: {
                  'merge-base': [{ code: 1, },],
                  log: [{ code: 128, stderr: 'fatal: bad object\n', },],
                },
              },),
              head: 'f'.repeat(40,),
              candidate: 'a'.repeat(40,),
              deepening: present({
                detail: '',
                cut: new Date('2026-12-05T09:00:05.000Z',),
                shallow: true,
              },),
            },),).toBe('missing',);
          },
        },),
        it({
          name: 'answers a commit as elsewhere when the store read without deepening at all',
          fn: async () => {
            /**
             The read under test.
             */
            const { ancestryOf, NOTHING_FOUND, present, } = await import('../dist/final/node/ci-push-checks-testing.mjs',);
            expect(await ancestryOf({
              runner: scriptedGit({
                asked: [],
                answers: { 'merge-base': [{ code: 1, },], },
              },),
              head: 'f'.repeat(40,),
              candidate: 'a'.repeat(40,),
              deepening: NOTHING_FOUND,
            },),).toBe('elsewhere',);
          },
        },),
      ],
    },),

    //endregion What one written answer says the deepening asked Git
  ],
},);
