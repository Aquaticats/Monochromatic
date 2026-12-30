/**
 `wait-for-a-github-run` on a red run: it names every red check after the run's line, with the job's number and the first
 lines that say what is red, using saved excerpts of two real runs; on another workflow it lists the failed jobs and steps.
 The fixtures hold only what the command reads, trimmed from runs 52390750161 and 52386637214 of 2026-12-28.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { delimiter, dirname, join, } from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';
import { promisify, } from 'node:util';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { fixtureGit, } from './git-of-a-throwaway-repository-fixture.ts';

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
const execFileAsync = promisifyExecFile(execFile,);

/**
 The waiter command's source, which the test runs as a program.
 */
const WAIT_COMMAND = new URL('wait-for-a-github-run.ts', import.meta.url,).pathname;

/**
 The deadline of a command that is to end by itself.
 It only bounds a hang: no test waits for it, and a slow machine must not reach it.
 It also serves as the time between two asks of GitHub,
 because the command calls a list abandoned after a few of those,
 and a list a test wrote before a slow start must not be called that.
 */
const COMMAND_DEADLINE_SECONDS = 60;

/**
 When a command that did not even keep its own deadline is killed.
 */
const COMMAND_KILL_MILLISECONDS = 2 * COMMAND_DEADLINE_SECONDS * 1_000;

/**
 The folder of saved excerpts beside this test.
 */
const FIXTURES = new URL('github-run-failure-fixtures/', import.meta.url,).pathname;

/**
 The push-checks run's saved jobs and logs.
 */
const PUSH_CHECKS_RUN = 52_390_750_161;
const PUSH_CHECKS_JOBS = join(FIXTURES, 'push-checks-jobs.json',);
const PUSH_CHECKS_STATUS_JOB = 162_060_259_942;
const PUSH_CHECKS_STATUS_LOG = join(FIXTURES, 'push-checks-status-job.log.txt',);
const PACKAGE_TESTS_JOB = 162_054_638_291;
const PACKAGE_TESTS_LOG = join(FIXTURES, 'package-tests-job.log.txt',);
const RUST_LINT_JOB = 162_054_638_286;
const RUST_LINT_LOG = join(FIXTURES, 'rust-lint-job.log.txt',);
const RUST_TESTS_JOB = 162_054_639_355;
const RUST_TESTS_LOG = join(FIXTURES, 'rust-tests-job.log.txt',);

/**
 The ZFS worktree-tests run's saved jobs and logs.
 */
const ZFS_WORKTREE_RUN = 52_386_637_214;
const ZFS_WORKTREE_JOBS = join(FIXTURES, 'zfs-worktree-jobs.json',);
const ZFS_RED_SHARE_JOB = 162_045_023_875;
const ZFS_RED_SHARE_LOG = join(FIXTURES, 'zfs-red-share-job.log.txt',);
const ZFS_CHECK_JOB = 162_049_536_449;
const ZFS_CHECK_LOG = join(FIXTURES, 'zfs-check-job.log.txt',);

/**
 The real list line of each saved run, as the shared list held it on 2026-12-28.
 */
const PUSH_CHECKS_LINE = `${String(PUSH_CHECKS_RUN,)} completed failure | push-checks | fix/git-policy-cli-a-lane-for-the-relink-and-zfs-tests-that-never-ran | b30cf790169 | workflow_dispatch | 2026-12-28T21:36:45Z | 2026-12-28T21:47:31Z`;
const ZFS_WORKTREE_LINE = `${String(ZFS_WORKTREE_RUN,)} completed failure | git-wrapper-zfs-worktree-tests | fix/git-policy-cli-a-lane-for-the-relink-and-zfs-tests-that-never-ran | 3f9d269b29b | workflow_dispatch | 2026-12-28T21:12:28Z | 2026-12-28T21:29:39Z`;

/**
 How long the long job log of a test is: more than the 8 MiB any other command of this package may print. The wrapper's
 whole test run printed 59 MB in run 52401564526.
 */
const LONG_LOG_BYTES = 9 * 1_048_576;

/**
 The header every written list starts with.
 */
const HEADER_SUFFIX = '; id status conclusion | workflow | branch | commit | event | created | updated | attempt';

/**
 How many characters of a run's commit the shared list keeps.
 */
const LIST_COMMIT_CHARACTERS = 11;

/**
 The status the waiter ends with when the local repository does not know the asked commit.
 */
const UNKNOWN_COMMIT_STATUS = 4;

/**
 The git author variables a test commit runs with.
 */
const TEST_GIT_AUTHOR_ENVIRONMENT: Readonly<Record<string, string>> = {
  GIT_AUTHOR_NAME: 'fixture',
  GIT_AUTHOR_EMAIL: 'fixture@example.invalid',
  GIT_COMMITTER_NAME: 'fixture',
  GIT_COMMITTER_EMAIL: 'fixture@example.invalid',
};

/**
 The stand-in `gh`: it serves the current-run, jobs and job-log answers a test plans, and logs every call's words.

 A test that plans no current-run answer gets the stand-in's own completed first attempt, which says only that this
 stand-in serves the check and makes no claim about a real run.

 @example
 ```ts
 await writeStandInGh({ folder: fixture.bins, });
 ```
 */
const STAND_IN_GH_BODY = [
  "const fs = require('node:fs');",
  'const args = process.argv.slice(2);',
  `fs.appendFileSync(process.env.STAND_IN_GH_LOG, args.join(' ') + '\\n');`,
  "const plan = JSON.parse(fs.readFileSync(process.env.STAND_IN_GH_PLAN, 'utf8'));",
  "if (args[0] === 'run' && args[1] === 'view') {",
  '  const answer = plan.jobs ?? { status: 2, stderr: `stand-in gh: no jobs answer planned\\n` };',
  "  if (answer.stderr) process.stderr.write(answer.stderr);",
  "  if (answer.json !== undefined) process.stdout.write(JSON.stringify(answer.json));",
  "  else if (answer.stdout !== undefined) process.stdout.write(answer.stdout);",
  '  process.exit(answer.status ?? 0);',
  '}',
  "const route = args.find(function isRoute(word) { return word.startsWith('repos/'); }) ?? '';",
  "const logsMatch = route.endsWith('/logs');",
  "const runCheckMatch = route.includes('/actions/runs/') && !logsMatch;",
  'if (runCheckMatch) {',
  '  const answer = plan.run ?? { json: { run_attempt: 1, status: \'completed\' } };',
  '  if (answer.stderr) process.stderr.write(answer.stderr);',
  '  if (answer.json !== undefined) process.stdout.write(JSON.stringify(answer.json));',
  '  else if (answer.stdout !== undefined) process.stdout.write(answer.stdout);',
  '  process.exit(answer.status ?? 0);',
  '}',
  'if (logsMatch) {',
  "  const parts = route.split('/');",
  '  const id = parts[parts.length - 2];',
  '  const answer = plan.logs?.[id];',
  '  if (answer === undefined) {',
  String.raw`    process.stderr.write("stand-in gh: no log planned for job " + id + "\n");`,
  '    process.exit(2);',
  '  }',
  '  if (answer.stderr) process.stderr.write(answer.stderr);',
  "  if (answer.stdout !== undefined) fs.writeFileSync(1, answer.stdout);",
  '  process.exit(answer.status ?? 0);',
  '}',
  String.raw`process.stderr.write("stand-in gh: no answer planned for " + args.join(" ") + "\n");`,
  'process.exit(2);',
  '',
].join('\n');

/**
 A fixture folder with its stand-in `gh`, list file and plan file.
 */
type Fixture = {
  readonly path: string;
  readonly bins: string;
  readonly home: string;
  readonly state: string;
  readonly list: string;
  readonly plan: string;
  readonly ghLog: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Writes the stand-in `gh` as a Node program.

 @param folder - the folder the stand-in is written in
 */
async function writeStandInGh({ folder, }: { readonly folder: string },): Promise<void> {
  const file = join(folder, 'gh',);
  await writeFile(file, `#!/usr/bin/env node\n${STAND_IN_GH_BODY}`,);
  await chmod(file, 0o700,);
}

/**
 Makes a fixture folder with its stand-in `gh` and empty plan.

 @returns the fixture and how to remove it
 */
async function makeFixture(): Promise<Fixture> {
  const path = await mkdtemp(join(scratchRoot(), 'pi-wait-red-',),);
  const bins = join(path, 'bin',);
  const home = join(path, 'home',);
  const state = join(path, 'state',);
  const list = join(path, 'shared', 'runs.txt',);
  const plan = join(path, 'gh-plan.json',);
  const ghLog = join(path, 'gh.log',);
  await Promise.all([mkdir(bins,), mkdir(home,), mkdir(state,),],);
  await writeStandInGh({ folder: bins, },);
  await writeFile(plan, JSON.stringify({ logs: {}, },),);
  await writeFile(ghLog, '',);
  return {
    path,
    bins,
    home,
    state,
    list,
    plan,
    ghLog,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Writes one list holding the named run lines.

 @param fixture - the fixture whose list is written
 @param lines - each run's line
 */
async function writeList({ fixture, lines, }: { readonly fixture: Fixture; readonly lines: readonly string[] },): Promise<void> {
  await mkdir(dirname(fixture.list,), { recursive: true, },);
  await writeFile(
    fixture.list,
    [
      `# asked ${new Date()
        .toISOString()}${HEADER_SUFFIX}`,
      ...lines,
      '',
    ].join('\n',),
  );
}

/**
 Writes the plan the stand-in `gh` serves.

 @param fixture - the fixture whose stand-in serves it
 @param plan - the jobs answer and each job's log answer
 */
async function setPlan({
  fixture,
  plan,
}: {
  readonly fixture: Fixture;
  readonly plan: {
    readonly run?: Record<string, unknown>;
    readonly jobs?: Record<string, unknown>;
    readonly logs?: Readonly<Record<string, Record<string, unknown>>>;
  };
},): Promise<void> {
  await writeFile(fixture.plan, JSON.stringify({ logs: {}, ...plan, },),);
}

/**
 Runs the waiter command with the words a test gives it and answers its status and streams.

 @param fixture - the fixture whose folders and stand-in come from
 @param words - the command's own words
 @returns its status and both streams
 */
async function runWaiterWithWords({
  fixture,
  words,
}: {
  readonly fixture: Fixture;
  readonly words: readonly string[];
},): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  try {
    const done = await execFileAsync(process.execPath, [
      WAIT_COMMAND,
      ...words,
    ], {
      cwd: fixture.path,
      env: {
        PATH: [fixture.bins, dirname(process.execPath,), '/usr/bin', '/bin',].join(delimiter,),
        HOME: fixture.home,
        XDG_STATE_HOME: fixture.state,
        TMPDIR: fixture.path,
        DBUS_SESSION_BUS_ADDRESS: '',
        STAND_IN_GH_PLAN: fixture.plan,
        STAND_IN_GH_LOG: fixture.ghLog,
      },
      encoding: 'utf8',
      timeout: COMMAND_KILL_MILLISECONDS,
      killSignal: 'SIGKILL',
    },);
    return { status: 0, stdout: done.stdout, stderr: done.stderr, };
  }
  catch (caught) {
    const failure = caught as {
      readonly code?: unknown;
      readonly stdout?: unknown;
      readonly stderr?: unknown;
    };
    return {
      status: ((typeof failure.code) === 'number') ? failure.code : 1,
      stdout: ((typeof failure.stdout) === 'string') ? failure.stdout : '',
      stderr: ((typeof failure.stderr) === 'string') ? failure.stderr : '',
    };
  }
}

/**
 Runs the waiter command for one run number and answers its status and streams.

 @param fixture - the fixture whose folders and stand-in come from
 @param runId - the run to wait for
 @returns its status and both streams
 */
async function runWaiter({
  fixture,
  runId,
}: {
  readonly fixture: Fixture;
  readonly runId: number;
},): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  return await runWaiterWithWords({
    fixture,
    words: [
      `--run=${String(runId,)}`,
      `--file=${fixture.list}`,
      `--deadline-seconds=${String(COMMAND_DEADLINE_SECONDS,)}`,
      '--period-seconds=0.02',
      `--seconds-between-asks=${String(COMMAND_DEADLINE_SECONDS,)}`,
    ],
  },);
}

/**
 Forms one shared-list line for a run of a test.

 @param fields - the run's fields
 @returns the list line

 @example
 ```ts
 const line = listLineOf({ id: 100, commit: 'abcdef1234567890', status: 'completed', conclusion: 'success', });
 ```
 */
function listLineOf({
  id,
  commit,
  status = 'completed',
  conclusion = 'success',
  workflow = 'push-checks',
  branch = 'main',
  event = 'push',
  attempt = 1,
}: {
  readonly id: number;
  readonly commit: string;
  readonly status?: string;
  readonly conclusion?: string;
  readonly workflow?: string;
  readonly branch?: string;
  readonly event?: string;
  readonly attempt?: number;
},): string {
  return `${String(id,)} ${status} ${conclusion} | ${workflow} | ${branch} | ${commit.slice(0, LIST_COMMIT_CHARACTERS,)} | ${event} | 2026-12-28T00:00:00Z | 2026-12-28T00:01:00Z | ${String(attempt,)}`;
}

/**
 Waits for something a running command does, and ends when the command ended without doing it.

 The command has its own deadline, so this wait has none:
 a machine that starts the command slowly makes the test slower and not red.

 @param request - what the command is to do, how to see it and the running command
 @returns nothing once the condition came true
 @throws Error naming the condition and the command's answer when the command ended without it
 */
async function waitUntilTheCommandDid({
  what,
  condition,
  command,
}: {
  readonly what: string;
  readonly condition: () => Promise<boolean>;
  readonly command: Promise<Readonly<Record<string, unknown>>>;
},): Promise<void> {
  /* oxlint-disable eslint/no-await-in-loop -- one short pause, then the next look at a file the command writes. */
  for (;;) {
    const answer = await Promise.race([command, wait(10,),],);
    if (await condition()) {
      return;
    }
    if (answer !== undefined) {
      throw new Error(`the command ended without ${what}: ${JSON.stringify(answer,)}`,);
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
}

/**
 Asks the standing Git a question in the fixture's throwaway repository.

 @param fixture - the fixture holding the repository
 @param words - git's own words
 @returns what git printed, trimmed
 */
async function gitInFixture({
  fixture,
  words,
}: {
  readonly fixture: Fixture;
  readonly words: readonly string[];
},): Promise<string> {
  const answered = await fixtureGit({
    words,
    folder: fixture.path,
    environment: {
      ...TEST_GIT_AUTHOR_ENVIRONMENT,
      HOME: fixture.home,
    },
  },);
  if (answered.status !== 0) {
    throw new Error(`git ${words.join(' ',)} answered status ${String(answered.status,)}: ${answered.stderr}`,);
  }
  return answered.stdout.trim();
}

/**
 Makes the fixture folder a throwaway Git repository with one main branch and no commits yet.

 @param fixture - the fixture to make a repository of
 */
async function initRepository({ fixture, }: { readonly fixture: Fixture },): Promise<void> {
  await gitInFixture({
    fixture,
    words: ['init', '--quiet', '--initial-branch=main',],
  },);
}

/**
 Writes a file and commits it in the fixture's repository.

 @param fixture - the fixture holding the repository
 @param path - the file's path from the repository root
 @param text - the file's content
 @returns the new commit's full hash
 */
async function commitFile({
  fixture,
  path,
  text,
}: {
  readonly fixture: Fixture;
  readonly path: string;
  readonly text: string;
},): Promise<string> {
  await writeFile(join(fixture.path, path,), text,);
  await gitInFixture({ fixture, words: ['add', '--', path,], },);
  await gitInFixture({
    fixture,
    words: ['commit', '--quiet', `--message=${text}`, '--', path,],
  },);
  return await gitInFixture({ fixture, words: ['rev-parse', 'HEAD',], },);
}

/**
 Makes an unrelated root commit on an orphan branch of the fixture's repository, then returns to main.

 @param fixture - the fixture holding the repository
 @param path - a file path no commit of main uses
 @returns the unrelated commit's full hash
 */
async function unrelatedCommit({
  fixture,
  path,
}: {
  readonly fixture: Fixture;
  readonly path: string;
},): Promise<string> {
  await gitInFixture({ fixture, words: ['switch', '--quiet', '--orphan', 'unrelated',], },);
  const commit = await commitFile({
    fixture,
    path,
    text: 'unrelated\n',
  },);
  await gitInFixture({ fixture, words: ['switch', '--quiet', 'main',], },);
  return commit;
}

/**
 Builds the words of a commit wait of the fixture's list.

 @param fixture - the fixture holding the list
 @param commit - the commit the wait asks for
 @param extra - further words, such as a deadline or workflow
 @returns the command's words
 */
function commitWaitWords({
  fixture,
  commit,
  extra = [],
}: {
  readonly fixture: Fixture;
  readonly commit: string;
  readonly extra?: readonly string[];
},): readonly string[] {
  return [
    `--commit=${commit}`,
    `--file=${fixture.list}`,
    `--deadline-seconds=${String(COMMAND_DEADLINE_SECONDS,)}`,
    '--period-seconds=0.02',
    `--seconds-between-asks=${String(COMMAND_DEADLINE_SECONDS,)}`,
    ...extra,
  ];
}

/**
 Serves the saved push-checks run's jobs and job logs.

 @param fixture - the fixture whose stand-in serves them
 */
async function servePushChecksRedRun({ fixture, }: { readonly fixture: Fixture },): Promise<void> {
  await setPlan({
    fixture,
    plan: {
      jobs: { json: JSON.parse(await readFile(PUSH_CHECKS_JOBS, 'utf8',),), },
      logs: {
        [String(PUSH_CHECKS_STATUS_JOB,)]: { stdout: await readFile(PUSH_CHECKS_STATUS_LOG, 'utf8',), },
        [String(PACKAGE_TESTS_JOB,)]: { stdout: await readFile(PACKAGE_TESTS_LOG, 'utf8',), },
        [String(RUST_LINT_JOB,)]: { stdout: await readFile(RUST_LINT_LOG, 'utf8',), },
        [String(RUST_TESTS_JOB,)]: { stdout: await readFile(RUST_TESTS_LOG, 'utf8',), },
      },
    },
  },);
}

/**
 Serves the saved ZFS worktree-tests run's jobs and job logs.

 @param fixture - the fixture whose stand-in serves them
 @param successfulRedJob - whether the red share job reports conclusion success while its step failed
 */
async function serveZfsWorktreeRedRun({
  fixture,
  successfulRedJob = false,
}: {
  readonly fixture: Fixture;
  readonly successfulRedJob?: boolean;
},): Promise<void> {
  const jobs = JSON.parse(await readFile(ZFS_WORKTREE_JOBS, 'utf8',),) as {
    jobs: { databaseId: number; conclusion: string }[];
  };
  if (successfulRedJob) {
    const redJob = jobs.jobs.find(function isRedShare(job,) {
      return job.databaseId === ZFS_RED_SHARE_JOB;
    },);
    if (redJob !== undefined) redJob.conclusion = 'success';
  }
  await setPlan({
    fixture,
    plan: {
      jobs: { json: jobs, },
      logs: {
        [String(ZFS_RED_SHARE_JOB,)]: { stdout: await readFile(ZFS_RED_SHARE_LOG, 'utf8',), },
        [String(ZFS_CHECK_JOB,)]: { stdout: await readFile(ZFS_CHECK_LOG, 'utf8',), },
      },
    },
  },);
}

await describe({
  name: '',
  children: [
    describe({
      name: 'wait-for-a-github-run on a red run',
      children: [
        it({
          name: 'names every red check, its job number and what is red, and ignores a test-printed error line',
          fn: async () => {
            await using fixture = await makeFixture();
            await writeList({ fixture, lines: [PUSH_CHECKS_LINE,], },);
            await servePushChecksRedRun({ fixture, },);
            const ran = await runWaiter({ fixture, runId: PUSH_CHECKS_RUN, },);
            expect(ran.status,).toBe(1,);
            const lines = ran.stdout.split('\n',);
            expect(lines[0],).toBe(`${PUSH_CHECKS_LINE} | 1`,);
            expect(ran.stdout,).toContain(`red check package-tests (job ${String(PACKAGE_TESTS_JOB,)}):`,);
            expect(ran.stdout,).toContain(`gh run rerun --job ${String(PACKAGE_TESTS_JOB,)} --repo Aquaticats/Monochromatic`,);
            expect(ran.stdout,).toContain('red package/monorepo-task/core-exec: its test task ended with exit status 1',);
            expect(ran.stdout,).toContain('unit test file failed: src/depends.unit.test.ts',);
            expect(ran.stdout,).toContain(`red check rust-lint (job ${String(RUST_LINT_JOB,)}):`,);
            expect(ran.stdout,).toContain(`gh run rerun --job ${String(RUST_LINT_JOB,)} --repo Aquaticats/Monochromatic`,);
            expect(ran.stdout,).toContain('error: `began` shadows a previous, unrelated binding',);
            expect(ran.stdout,).toContain('--> src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_support_fixture_service_readiness_tests.rs:152:9',);
            expect(ran.stdout,).toContain(`red check rust-tests (job ${String(RUST_TESTS_JOB,)}):`,);
            expect(ran.stdout,).toContain(`gh run rerun --job ${String(RUST_TESTS_JOB,)} --repo Aquaticats/Monochromatic`,);
            expect(ran.stdout,).toContain('red package/zfs/request-to-openzfs-kernel-device: its test task ended with exit status 1',);
            expect(ran.stdout,).toContain('Error: the guest backend no longer holds: the recipe names no backend\'s shared folder of its own',);
            expect(ran.stdout,).not.toContain('//package/logger/core:build failed',);
            expect(ran.stderr,).toBe('',);
          },
        },),
        it({
          name: 'lists the red share job, its failed step and the Rust test panic on another workflow',
          fn: async () => {
            await using fixture = await makeFixture();
            await writeList({ fixture, lines: [ZFS_WORKTREE_LINE,], },);
            await serveZfsWorktreeRedRun({ fixture, },);
            const ran = await runWaiter({ fixture, runId: ZFS_WORKTREE_RUN, },);
            expect(ran.status,).toBe(1,);
            expect(ran.stdout.split('\n',)[0],).toBe(`${ZFS_WORKTREE_LINE} | 1`,);
            expect(ran.stdout,).toContain(`failed job ${String(ZFS_RED_SHARE_JOB)} "share (add-family 10)" (failure):`,);
            expect(ran.stdout,).toContain(`gh run rerun --job ${String(ZFS_RED_SHARE_JOB)} --repo Aquaticats/Monochromatic`,);
            expect(ran.stdout,).toContain('failed step 7 "Run one share of the ZFS add suite on this machine" (failure)',);
            expect(ran.stdout,).toContain('thread \'zfs_add_guest::unfinished_add::an_add_cut_off_after_its_clean_step_settles_by_itself\' (5354) panicked at src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_add_unfinished_guest_tests.rs:134:5:',);
            expect(ran.stdout,).toContain(`failed job ${String(ZFS_CHECK_JOB)} "check every share and test" (failure):`,);
            expect(ran.stdout,).toContain(`gh run rerun --job ${String(ZFS_CHECK_JOB)} --repo Aquaticats/Monochromatic`,);
            expect(ran.stdout,).toContain('failed step 6 "Fail when a share or a test is missing or red" (failure)',);
            expect(ran.stdout,).toContain('Error: the add suite\'s ran names do not match the archive\'s names:');
          },
        },),
        it({
          name: 'says when a step failed inside a job that ended success',
          fn: async () => {
            await using fixture = await makeFixture();
            await writeList({ fixture, lines: [ZFS_WORKTREE_LINE,], },);
            await serveZfsWorktreeRedRun({ fixture, successfulRedJob: true, },);
            const ran = await runWaiter({ fixture, runId: ZFS_WORKTREE_RUN, },);
            expect(ran.status,).toBe(1,);
            expect(ran.stdout,).toContain(`step 7 "Run one share of the ZFS add suite on this machine" failed inside job ${String(ZFS_RED_SHARE_JOB)} "share (add-family 10)", which ended "success"`,);
            expect(ran.stdout,).toContain(`gh run rerun --job ${String(ZFS_RED_SHARE_JOB)} --repo Aquaticats/Monochromatic`,);
          },
        },),
        it({
          name: 'says GitHub did not answer and still ends with the run\'s status',
          fn: async () => {
            await using fixture = await makeFixture();
            await writeList({ fixture, lines: [PUSH_CHECKS_LINE,], },);
            await setPlan({
              fixture,
              plan: {
                jobs: { status: 1, stderr: 'gh: Bad Gateway (HTTP 502)\n', },
              },
            },);
            const ran = await runWaiter({ fixture, runId: PUSH_CHECKS_RUN, },);
            expect(ran.status,).toBe(1,);
            expect(ran.stdout,).toBe(`${PUSH_CHECKS_LINE} | 1\n`,);
            expect(ran.stderr,).toContain(`could not read what failed from GitHub for run ${String(PUSH_CHECKS_RUN,)}`);
            expect(ran.stderr,).toContain('Bad Gateway');
          },
        },),
        it({
          name: 'says GitHub did not answer whether the completed run started again and goes on by the list',
          fn: async () => {
            await using fixture = await makeFixture();
            await writeList({ fixture, lines: [PUSH_CHECKS_LINE,], },);
            await setPlan({
              fixture,
              plan: {
                run: { status: 1, stderr: 'gh: Bad Gateway (HTTP 502)\n', },
                jobs: { json: { jobs: [], }, },
              },
            },);
            const ran = await runWaiter({ fixture, runId: PUSH_CHECKS_RUN, },);
            expect(ran.status,).toBe(1,);
            expect(ran.stdout.split('\n',)[0],).toBe(`${PUSH_CHECKS_LINE} | 1`,);
            expect(ran.stderr,).toContain('GitHub did not answer');
            expect(ran.stderr,).toContain('Bad Gateway');
            expect(ran.stderr,).toContain('going on by the list');
            const log = await readFile(fixture.ghLog, 'utf8',);
            expect(log.split('\n',).filter(function isRunCheck(line,) {
              return line === `api repos/Aquaticats/Monochromatic/actions/runs/${String(PUSH_CHECKS_RUN,)}`;
            },).length,).toBe(1,);
          },
        },),
        it({
          name: 'names a job log GitHub did not answer and still shows the other red checks',
          fn: async () => {
            await using fixture = await makeFixture();
            await writeList({ fixture, lines: [PUSH_CHECKS_LINE,], },);
            await servePushChecksRedRun({ fixture, },);
            const planText = await readFile(fixture.plan, 'utf8',);
            const plan = JSON.parse(planText,) as { logs: Record<string, unknown>; };
            plan.logs[String(RUST_LINT_JOB,)] = { status: 1, stderr: 'gh: Internal Server Error (HTTP 500)\n', };
            await writeFile(fixture.plan, JSON.stringify(plan,),);
            const ran = await runWaiter({ fixture, runId: PUSH_CHECKS_RUN, },);
            expect(ran.status,).toBe(1,);
            expect(ran.stderr,).toContain(`could not read log of job ${String(RUST_LINT_JOB,)}`);
            expect(ran.stderr,).toContain('Internal Server Error');
            expect(ran.stdout,).toContain(`red check rust-lint (job ${String(RUST_LINT_JOB,)}):`,);
            expect(ran.stdout,).toContain(`red check package-tests (job ${String(PACKAGE_TESTS_JOB,)}):`,);
          },
        },),
        it({
          name: 'names the failed tests of a log longer than other commands may print, and no panic of a passing test',
          fn: async () => {
            await using fixture = await makeFixture();
            await writeList({ fixture, lines: [PUSH_CHECKS_LINE,], },);
            await servePushChecksRedRun({ fixture, },);
            const plan = JSON.parse(await readFile(fixture.plan, 'utf8',),) as { logs: Record<string, unknown>; };
            const passing = [
              "2026-12-28T22:50:00.0000000Z     thread 'tests::a_refused_table_panics' (309612) panicked at src/support.rs:285:13:",
              '2026-12-28T22:50:00.0000000Z     the table repeats a letter',
              '',
            ].join('\n',);
            const red = [
              "2026-12-28T22:50:01.0000000Z     thread 'forwarded::makes_no_clone' (506147) panicked at src/forwarded_tests.rs:159:9:",
              '2026-12-28T22:50:01.0000000Z     note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace',
              '2026-12-28T22:50:01.0000000Z     one clone before the exec',
              '2026-12-28T22:52:11.0000000Z      Summary [ 356.000s] 16144 tests run: 16142 passed (4 slow), 2 failed, 66 skipped',
              '2026-12-28T22:52:11.0000000Z         FAIL [   0.110s] (13455/16144) wrapper stacking::a_detached_head_stays',
              '2026-12-28T22:52:11.0000000Z         FAIL [   0.232s] (14570/16144) wrapper::native_binary forwarded::makes_no_clone',
              '2026-12-28T22:52:11.0000000Z error: test run failed',
              '',
            ].join('\n',);
            plan.logs[String(RUST_TESTS_JOB,)] = {
              stdout: `${passing.repeat(Math.ceil(LONG_LOG_BYTES / passing.length,),)}${red}`,
            };
            await writeFile(fixture.plan, JSON.stringify(plan,),);
            const ran = await runWaiter({ fixture, runId: PUSH_CHECKS_RUN, },);
            expect(ran.status,).toBe(1,);
            expect(ran.stderr,).toBe('',);
            expect(ran.stdout,).toContain('FAIL [   0.110s] (13455/16144) wrapper stacking::a_detached_head_stays',);
            expect(ran.stdout,).toContain('FAIL [   0.232s] (14570/16144) wrapper::native_binary forwarded::makes_no_clone',);
            expect(ran.stdout,).toContain('panicked at src/forwarded_tests.rs:159:9:',);
            expect(ran.stdout,).toContain('one clone before the exec',);
            expect(ran.stdout,).not.toContain('a_refused_table_panics',);
          },
        },),
        it({
          name: 'names the findings of the repository lint, and not an error line a test printed',
          fn: async () => {
            await using fixture = await makeFixture();
            await writeList({ fixture, lines: [PUSH_CHECKS_LINE,], },);
            await servePushChecksRedRun({ fixture, },);
            const plan = JSON.parse(await readFile(fixture.plan, 'utf8',),) as { logs: Record<string, unknown>; };
            plan.logs[String(RUST_LINT_JOB,)] = {
              stdout: [
                '2026-12-28T22:46:00.0000000Z ##[error]//package/sample:lint failed',
                '2026-12-28T22:46:01.0000000Z ##[error]The lint printed 18 finding(s); 1 error finding(s), so this check fails. They are: rust/max-lines src/long.rs.',
                '2026-12-28T22:46:01.0000000Z ##[error]Process completed with exit code 1.',
                '',
              ].join('\n',),
            };
            await writeFile(fixture.plan, JSON.stringify(plan,),);
            const ran = await runWaiter({ fixture, runId: PUSH_CHECKS_RUN, },);
            expect(ran.status,).toBe(1,);
            expect(ran.stdout,).toContain('  The lint printed 18 finding(s); 1 error finding(s), so this check fails. They are: rust/max-lines src/long.rs.',);
            expect(ran.stdout,).not.toContain('//package/sample:lint failed',);
            expect(ran.stdout,).not.toContain('no cause line named',);
          },
        },),
        it({
          name: 'asks GitHub once about a completed run and reads no jobs of a successful run',
          fn: async () => {
            await using fixture = await makeFixture();
            const successLine = `99 completed success | push-checks | main | 123456789ab | push | 2026-12-28T00:00:00Z | 2026-12-28T00:01:00Z | 1`;
            await writeList({ fixture, lines: [successLine,], },);
            await setPlan({ fixture, plan: {}, },);
            const ran = await runWaiter({ fixture, runId: 99, },);
            expect(ran.status,).toBe(0,);
            expect(ran.stdout,).toBe(`${successLine}\n`,);
            expect(await readFile(fixture.ghLog, 'utf8',),).toBe('api repos/Aquaticats/Monochromatic/actions/runs/99\n',);
          },
        },),
        it({
          name: 'says how to wait for the commit when a run ended cancelled as a push run of a branch',
          fn: async () => {
            await using fixture = await makeFixture();
            const cancelledLine = listLineOf({
              id: 100,
              commit: 'abcdef1234567890',
              conclusion: 'cancelled',
            },);
            await writeList({ fixture, lines: [cancelledLine,], },);
            await setPlan({
              fixture,
              plan: {
                jobs: { json: { jobs: [], }, },
              },
            },);
            const ran = await runWaiter({ fixture, runId: 100, },);
            expect(ran.status,).toBe(1,);
            const lines = ran.stdout.split('\n',);
            expect(lines[0],).toBe(cancelledLine,);
            expect(lines[1],).toContain('--commit=abcdef12345',);
            expect(lines[1],).toContain('--branch=main',);
            expect(lines[1],).toContain('--workflow=push-checks',);
          },
        },),
      ],
    },),
    describe({
      name: 'wait-for-a-github-run --commit',
      children: [
        it({
          name: 'waits for the run of the very commit and ends 0 with its line',
          fn: async () => {
            await using fixture = await makeFixture();
            await initRepository({ fixture, },);
            const commit = await commitFile({
              fixture,
              path: 'one.txt',
              text: 'one\n',
            },);
            const later = await commitFile({
              fixture,
              path: 'one.txt',
              text: 'two\n',
            },);
            const line = listLineOf({ id: 100, commit, },);
            const laterCancelled = listLineOf({
              id: 200,
              commit: later,
              conclusion: 'cancelled',
            },);
            await writeList({ fixture, lines: [laterCancelled, line,], },);
            const ran = await runWaiterWithWords({
              fixture,
              words: commitWaitWords({ fixture, commit, },),
            },);
            expect(ran.status,).toBe(0,);
            expect(ran.stdout,).toBe(`${line}\n`,);
            expect(ran.stderr,).toBe('',);
          },
        },),
        it({
          name: 'waits when a covering run the list calls completed started again, and names the attempt',
          fn: async () => {
            await using fixture = await makeFixture();
            await initRepository({ fixture, },);
            const commit = await commitFile({
              fixture,
              path: 'one.txt',
              text: 'one\n',
            },);
            const firstAttempt = listLineOf({
              id: 100,
              commit,
              conclusion: 'failure',
              attempt: 1,
            },);
            const secondAttempt = listLineOf({
              id: 100,
              commit,
              attempt: 2,
            },);
            await writeList({ fixture, lines: [firstAttempt,], },);
            await setPlan({
              fixture,
              plan: {
                run: { json: { run_attempt: 2, status: 'in_progress', }, },
              },
            },);
            const waiting = runWaiterWithWords({
              fixture,
              words: commitWaitWords({ fixture, commit, },),
            },);
            await waitUntilTheCommandDid({
              what: 'asking GitHub about run 100',
              command: waiting,
              condition: async () => {
                const log = await readFile(fixture.ghLog, 'utf8',);
                return log.split('\n',).some(function isRunCheck(line,) {
                  return line === 'api repos/Aquaticats/Monochromatic/actions/runs/100';
                },);
              },
            },);
            await writeList({ fixture, lines: [secondAttempt,], },);
            const ran = await waiting;
            expect(ran.status,).toBe(0,);
            expect(ran.stdout,).toBe(`${secondAttempt}\n`,);
            expect(ran.stderr,).toBe('',);
            const log = await readFile(fixture.ghLog, 'utf8',);
            expect(log.split('\n',).filter(function isRunCheck(line,) {
              return line === 'api repos/Aquaticats/Monochromatic/actions/runs/100';
            },).length,).toBe(1,);
          },
        },),
        it({
          name: 'passes over a replaced run and waits for the next run that contains the commit',
          fn: async () => {
            await using fixture = await makeFixture();
            await initRepository({ fixture, },);
            const commit = await commitFile({
              fixture,
              path: 'one.txt',
              text: 'one\n',
            },);
            await commitFile({
              fixture,
              path: 'one.txt',
              text: 'two\n',
            },);
            const covering = await gitInFixture({ fixture, words: ['rev-parse', 'HEAD',], },);
            const cancelledLine = listLineOf({
              id: 100,
              commit,
              conclusion: 'cancelled',
            },);
            const coveringLine = listLineOf({ id: 200, commit: covering, },);
            await writeList({ fixture, lines: [coveringLine, cancelledLine,], },);
            const ran = await runWaiterWithWords({
              fixture,
              words: commitWaitWords({ fixture, commit, },),
            },);
            expect(ran.status,).toBe(0,);
            expect(ran.stdout,).toBe(`${coveringLine}\n`,);
            expect(ran.stderr,).toContain('run 100 was replaced by run 200',);
          },
        },),
        it({
          name: 'passes over two replaced runs in a row and names each replacement',
          fn: async () => {
            await using fixture = await makeFixture();
            await initRepository({ fixture, },);
            const first = await commitFile({
              fixture,
              path: 'one.txt',
              text: 'one\n',
            },);
            const second = await commitFile({
              fixture,
              path: 'one.txt',
              text: 'two\n',
            },);
            const third = await commitFile({
              fixture,
              path: 'one.txt',
              text: 'three\n',
            },);
            const firstLine = listLineOf({
              id: 100,
              commit: first,
              conclusion: 'cancelled',
            },);
            const secondLine = listLineOf({
              id: 200,
              commit: second,
              conclusion: 'cancelled',
            },);
            const thirdLine = listLineOf({ id: 300, commit: third, },);
            await writeList({
              fixture,
              lines: [
                thirdLine,
                secondLine,
                firstLine,
              ],
            },);
            const ran = await runWaiterWithWords({
              fixture,
              words: commitWaitWords({ fixture, commit: first, },),
            },);
            expect(ran.status,).toBe(0,);
            expect(ran.stdout,).toBe(`${thirdLine}\n`,);
            expect(ran.stderr,).toContain('run 100 was replaced by run 200',);
            expect(ran.stderr,).toContain('run 200 was replaced by run 300',);
          },
        },),
        it({
          name: 'waits when no covering run is listed yet, then takes the one listed',
          fn: async () => {
            await using fixture = await makeFixture();
            await initRepository({ fixture, },);
            const commit = await commitFile({
              fixture,
              path: 'one.txt',
              text: 'one\n',
            },);
            await writeList({ fixture, lines: [], },);
            const waiting = runWaiterWithWords({
              fixture,
              words: commitWaitWords({ fixture, commit, },),
            },);
            await wait(100,);
            await writeList({
              fixture,
              lines: [listLineOf({ id: 100, commit, },),],
            },);
            const ran = await waiting;
            expect(ran.status,).toBe(0,);
            expect(ran.stdout,).toBe(`${listLineOf({ id: 100, commit, })}\n`,);
          },
        },),
        it({
          name: 'passes over runs of another branch or workflow, and follows the workflow and branch options',
          fn: async () => {
            await using fixture = await makeFixture();
            await initRepository({ fixture, },);
            const commit = await commitFile({
              fixture,
              path: 'one.txt',
              text: 'one\n',
            },);
            const otherBranch = listLineOf({
              id: 300,
              commit,
              branch: 'other',
            },);
            const otherWorkflow = listLineOf({
              id: 301,
              commit,
              workflow: 'other-workflow',
            },);
            const mainLine = listLineOf({ id: 200, commit, },);
            const customLine = listLineOf({
              id: 400,
              commit,
              workflow: 'custom-workflow',
              branch: 'custom-branch',
            },);
            await writeList({
              fixture,
              lines: [
                customLine,
                otherBranch,
                otherWorkflow,
                mainLine,
              ],
            },);
            const defaultRun = await runWaiterWithWords({
              fixture,
              words: commitWaitWords({ fixture, commit, },),
            },);
            expect(defaultRun.status,).toBe(0,);
            expect(defaultRun.stdout,).toBe(`${mainLine}\n`,);
            const customRun = await runWaiterWithWords({
              fixture,
              words: commitWaitWords({
                fixture,
                commit,
                extra: ['--workflow=custom-workflow', '--branch=custom-branch',],
              },),
            },);
            expect(customRun.status,).toBe(0,);
            expect(customRun.stdout,).toBe(`${customLine}\n`,);
          },
        },),
        it({
          name: 'does not take an older run of the branch whose commit does not contain the asked one',
          fn: async () => {
            await using fixture = await makeFixture();
            await initRepository({ fixture, },);
            const commit = await commitFile({
              fixture,
              path: 'one.txt',
              text: 'one\n',
            },);
            const other = await unrelatedCommit({ fixture, path: 'other.txt', },);
            const coveringLine = listLineOf({ id: 100, commit, },);
            const otherLine = listLineOf({ id: 50, commit: other, },);
            await writeList({ fixture, lines: [otherLine, coveringLine,], },);
            const ran = await runWaiterWithWords({
              fixture,
              words: commitWaitWords({ fixture, commit, },),
            },);
            expect(ran.status,).toBe(0,);
            expect(ran.stdout,).toBe(`${coveringLine}\n`,);
          },
        },),
        it({
          name: 'does not take a run somebody started by hand, which can hold a single check',
          fn: async () => {
            await using fixture = await makeFixture();
            await initRepository({ fixture, },);
            const commit = await commitFile({
              fixture,
              path: 'one.txt',
              text: 'one\n',
            },);
            const coveringLine = listLineOf({ id: 100, commit, },);
            const byHandLine = listLineOf({ id: 50, commit, },)
              .replace(' | push | ', ' | workflow_dispatch | ',);
            await writeList({ fixture, lines: [byHandLine, coveringLine,], },);
            const ran = await runWaiterWithWords({
              fixture,
              words: commitWaitWords({ fixture, commit, },),
            },);
            expect(byHandLine,).toContain('workflow_dispatch',);
            expect(ran.status,).toBe(0,);
            expect(ran.stdout,).toBe(`${coveringLine}\n`,);
          },
        },),
        it({
          name: 'names the red checks of a red covering run and ends 1',
          fn: async () => {
            await using fixture = await makeFixture();
            await initRepository({ fixture, },);
            const commit = await commitFile({
              fixture,
              path: 'one.txt',
              text: 'one\n',
            },);
            await commitFile({
              fixture,
              path: 'one.txt',
              text: 'two\n',
            },);
            const covering = await gitInFixture({ fixture, words: ['rev-parse', 'HEAD',], },);
            const cancelledLine = listLineOf({
              id: 100,
              commit,
              conclusion: 'cancelled',
            },);
            const redLine = listLineOf({
              id: 200,
              commit: covering,
              conclusion: 'failure',
            },);
            await writeList({ fixture, lines: [redLine, cancelledLine,], },);
            await servePushChecksRedRun({ fixture, },);
            const ran = await runWaiterWithWords({
              fixture,
              words: commitWaitWords({ fixture, commit, },),
            },);
            expect(ran.status,).toBe(1,);
            const lines = ran.stdout.split('\n',);
            expect(lines[0],).toBe(redLine,);
            expect(ran.stdout,).toContain(`red check package-tests (job ${String(PACKAGE_TESTS_JOB,)}):`,);
            expect(ran.stderr,).toContain('run 100 was replaced by run 200',);
          },
        },),
        it({
          name: 'ends 3 at the deadline and names the last cancelled run when no later run covers the commit',
          fn: async () => {
            await using fixture = await makeFixture();
            await initRepository({ fixture, },);
            const commit = await commitFile({
              fixture,
              path: 'one.txt',
              text: 'one\n',
            },);
            const cancelledLine = listLineOf({
              id: 100,
              commit,
              conclusion: 'cancelled',
            },);
            await writeList({ fixture, lines: [cancelledLine,], },);
            const ran = await runWaiterWithWords({
              fixture,
              words: [
                `--commit=${commit}`,
                `--file=${fixture.list}`,
                '--deadline-seconds=0.15',
                '--period-seconds=0.03',
                `--seconds-between-asks=${String(COMMAND_DEADLINE_SECONDS,)}`,
              ],
            },);
            expect(ran.status,).toBe(3,);
            expect(ran.stderr,).toContain('the deadline passed',);
            expect(ran.stderr,).toContain('the last cancelled run was 100',);
          },
        },),
        it({
          name: 'says plainly when the local repository does not know the commit',
          fn: async () => {
            await using fixture = await makeFixture();
            await initRepository({ fixture, },);
            await writeList({ fixture, lines: [], },);
            const unknown = 'deadbeefdead';
            const ran = await runWaiterWithWords({
              fixture,
              words: commitWaitWords({ fixture, commit: unknown, },),
            },);
            expect(ran.status,).toBe(UNKNOWN_COMMIT_STATUS,);
            expect(ran.stderr,).toContain(`the local repository does not know commit "${unknown}" yet`,);
          },
        },),
        it({
          name: 'refuses both --run and --commit given together',
          fn: async () => {
            await using fixture = await makeFixture();
            const ran = await runWaiterWithWords({
              fixture,
              words: [
                '--run=100',
                '--commit=abcdef123456',
                `--file=${fixture.list}`,
                `--deadline-seconds=${String(COMMAND_DEADLINE_SECONDS,)}`,
              ],
            },);
            expect(ran.status,).not.toBe(0,);
            expect(ran.stderr,).toContain('--run and --commit cannot be given together',);
          },
        },),
        it({
          name: 'refuses neither --run nor --commit given',
          fn: async () => {
            await using fixture = await makeFixture();
            const ran = await runWaiterWithWords({
              fixture,
              words: [
                `--file=${fixture.list}`,
                `--deadline-seconds=${String(COMMAND_DEADLINE_SECONDS,)}`,
              ],
            },);
            expect(ran.status,).not.toBe(0,);
            expect(ran.stderr,).toContain('one of --run or --commit is required',);
          },
        },),
      ],
    },),
  ],
},);
