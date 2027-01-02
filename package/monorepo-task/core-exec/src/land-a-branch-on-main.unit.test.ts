/**
 The landing command against throwaway repositories with a local bare origin, a main checkout, worktrees of their own,
 their own HOME, and a stand-in for the quick checks handed in as a value.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { existsSync, } from 'node:fs';
import { chmod, mkdir, mkdtempDisposable, readFile, rm, writeFile, } from 'node:fs/promises';
import { dirname, join, } from 'node:path';
import { text, } from 'node:stream/consumers';
import { setTimeout as wait, } from 'node:timers/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  environmentACheckChildIsGiven,
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  runLandingCommand,
  runQuickChecksBeforeMain,
  type QuickChecksOutcome,
  type QuickChecksRunner,
} from '../dist/final/node/land-a-branch-testing.mjs';

/**
 How many hexadecimal characters a full commit hash has.
 */
const COMMIT_DIGITS = 40;

/**
 How long a test waits for the fixture's delayed merge to reach origin/main.
 */
const ORIGIN_WAIT_MILLISECONDS = 5_000;

/**
 How long a landing of a test waits for the origin, where the branch never comes to stand on the landed commit.
 */
const FURTHER_PUSH_WAIT_SECONDS = 5;

/**
 How often the test looks for the delayed merge on origin/main.
 */
const ORIGIN_LOOK_MILLISECONDS = 50;

/**
 How long a test waits for a stand-in child process to be gone.
 */
const PROCESS_GONE_WAIT_MILLISECONDS = 5_000;

/**
 How often a test looks for a stand-in child process to be gone.
 */
const PROCESS_GONE_LOOK_MILLISECONDS = 50;

/**
 How long the signal test waits for a killed stand-in or its child to be gone.
 */
const SIGNAL_GONE_WAIT_MILLISECONDS = 2_000;

/**
 How long a signal stand-in keeps its child and itself running before cleaning up.
 */
const SIGNAL_STAND_IN_LIFE_MILLISECONDS = 4_000;

/**
 How long the signal test waits for the stand-in program's process numbers file.
 */
const SIGNAL_PIDS_WAIT_MILLISECONDS = 5_000;

/**
 The process numbers the signal stand-in wrote down.
 */
type SignalPids = {
  readonly standIn: number;
  readonly child: number
};

/**
 A request to the quick-checks runner, with the streaming callback the landing passes.
 */
type StreamingRequest = Parameters<QuickChecksRunner>[0];

//region Fixture repository and stand-ins

/**
 What a fixture command answered.
 */
type ProgramAnswer = { readonly exitStatus: number; readonly stdout: string; readonly stderr: string; };

/**
 Runs one program to its end and captures both streams.

 @param program - program name or path
 @param args - arguments
 @param cwd - folder it runs in
 @param environment - its environment
 @param shell - whether a shell runs the command line

 @returns its status and both streams
 */
async function run({ program, args, cwd, environment, shell = false, }: {
  readonly program: string; readonly args: readonly string[]; readonly cwd: string;
  readonly environment: NodeJS.ProcessEnv; readonly shell?: boolean;
},): Promise<ProgramAnswer> {
  const child = spawn(program, [...args,], { cwd, env: environment, shell, stdio: ['ignore', 'pipe', 'pipe',], },);
  const [stdout, stderr,] = await Promise.all([text(child.stdout,), text(child.stderr,), once(child, 'close',),],);
  return { exitStatus: child.exitCode ?? (-1), stdout, stderr, };
}

/**
 Runs one Git command that must succeed and answers its trimmed standard output.

 @param cwd - folder Git runs in
 @param args - arguments after `git`
 @param environment - its environment

 @returns what Git wrote to standard output, trimmed
 */
async function gitStep({ cwd, args, environment, }: { readonly cwd: string; readonly args: readonly string[]; readonly environment: NodeJS.ProcessEnv; },): Promise<string> {
  const result = await run({ program: standingGitProgram, args, cwd, environment, },);
  if (result.exitStatus !== 0) throw new Error(`git ${args.join(' ',)} failed: ${result.stderr}`,);
  return result.stdout.trim();
}

/**
 Writes one file and commits it in a repository.

 @param root - repository or worktree folder
 @param path - repository-relative path
 @param content - file text
 @param message - commit message
 @param environment - environment Git gets
 */
async function commitFile({ root, path, content, message, environment, }: {
  readonly root: string; readonly path: string; readonly content: string;
  readonly message: string; readonly environment: NodeJS.ProcessEnv;
},): Promise<void> {
  await mkdir(dirname(join(root, path,),), { recursive: true, },);
  await writeFile(join(root, path,), content,);
  await gitStep({ cwd: root, args: ['add', '--', path,], environment, },);
  await gitStep({ cwd: root, args: ['commit', '--quiet', '--message', message, '--', path,], environment, },);
}

/**
 A throwaway repository with a local bare origin, a main checkout and one branch worktree.

 @param path - disposable folder holding it
 @param branch - branch name of the worktree

 @returns the repository's folders and environment
 */
type LandingFixture = {
  readonly root: string;
  readonly environment: NodeJS.ProcessEnv;
  readonly main: string;
  readonly origin: string;
  readonly worktree: string;
  readonly branch: string;
};

/**
 Source of the fixture's Git program: it writes a notice to standard error, starts the standing Git, and after a merge on
 main pushes main to origin as the repository's wrapper does.

 @param main - absolute path of the main checkout

 @returns the program's source
 */
function gitWrapperScript({ main, }: { readonly main: string; }): string {
  return `#!/usr/bin/env node
const { spawn, spawnSync } = require("node:child_process");
const args = process.argv.slice(2);
const realGit = ${JSON.stringify(standingGitProgram,)};
const main = ${JSON.stringify(main,)};
if (args[0] === "worktree" && process.env.FAKE_GIT_WORKTREE_FOLDERS) {
  require("node:fs").appendFileSync(process.env.FAKE_GIT_WORKTREE_FOLDERS, args[1] + " " + process.cwd() + "\\n");
}
if (process.env.FAKE_GIT_COMMANDS) {
  require("node:fs").appendFileSync(process.env.FAKE_GIT_COMMANDS, JSON.stringify({ args, cwd: process.cwd() }) + "\\n");
}
function run(argsToRun) {
  return spawnSync(realGit, argsToRun, { cwd: process.cwd(), env: process.env, stdio: "inherit" });
}
function pushMain() {
  if (process.env.FAKE_GIT_NO_PUSH === "1") return;
  run(["push", "--quiet", "origin", "main"]);
}
if (args[0] === "__finish_merge") {
  setTimeout(function finish() {
    const result = run(args.slice(1));
    if (result.status === 0) pushMain();
    process.exit(result.status ?? 1);
  }, 1500);
} else if (process.cwd() === main && args[0] === "merge" && args.includes("--no-ff")) {
  if (process.env.FAKE_GIT_DELAY_MERGE === "1") {
    const child = spawn(process.execPath, [process.argv[1], "__finish_merge", ...args], { cwd: process.cwd(), env: process.env, detached: true, stdio: "ignore" });
    child.unref();
    process.exit(0);
  }
  const events = process.env.FAKE_GIT_MERGE_EVENTS;
  if (events) require("node:fs").appendFileSync(events, "start\\n");
  const result = run(args);
  if (result.status === 0) {
    if (events) {
      spawnSync("sleep", ["0.4"]);
      require("node:fs").appendFileSync(events, "end\\n");
    }
    pushMain();
  }
  process.exit(result.status ?? 1);
} else {
  process.stderr.write("monochromatic-git-policy-cli: the commit service removed the worktree after its branch landed.\\n");
  process.exit(run(args).status ?? 1);
}
`;
}

/**
 Lays out the repository.

 @param path - disposable folder holding it
 @param branch - branch name of the worktree
 @param variables - extra variables the fixture's programs get

 @returns the fixture
 */
async function layOutLanding({ path, branch, variables, }: { readonly path: string; readonly branch: string; readonly variables?: Readonly<Record<string, string>>; },): Promise<LandingFixture> {
  const home = join(path, 'home',);
  const runtime = join(path, 'runtime',);
  const temporary = join(path, 'tmp',);
  const bin = join(path, 'bin',);
  await Promise.all([mkdir(home, { recursive: true, },), mkdir(runtime, { recursive: true, },), mkdir(temporary, { recursive: true, },), mkdir(bin, { recursive: true, },),],);
  const main = join(path, 'main',);
  const environment = {
    ...environmentACheckChildIsGiven({ folder: path, home, runtime, temporary, },),
    ...fixtureGitEnvironment({ runtimeDirectory: runtime, leadingSearchDirectories: [bin,], },),
    ...variables,
    GIT_AUTHOR_NAME: 'Fixture',
    GIT_AUTHOR_EMAIL: 'fixture@example.invalid',
    GIT_COMMITTER_NAME: 'Fixture',
    GIT_COMMITTER_EMAIL: 'fixture@example.invalid',
  };
  const wrapperPath = join(bin, 'git',);
  await writeFile(wrapperPath, gitWrapperScript({ main, },),);
  await chmod(wrapperPath, 0o755,);
  const origin = join(path, 'origin.git',);
  await gitStep({ cwd: path, args: ['init', '--bare', '--quiet', '--initial-branch=main', origin,], environment, },);
  await gitStep({ cwd: path, args: ['init', '--quiet', '--initial-branch=main', main,], environment, },);
  await writeFile(join(main, '.gitignore',), '.cache/\n',);
  await writeFile(join(main, 'base.txt',), 'base\n',);
  await gitStep({ cwd: main, args: ['add', '--all',], environment, },);
  await gitStep({ cwd: main, args: ['commit', '--quiet', '--message', 'base',], environment, },);
  await gitStep({ cwd: main, args: ['remote', 'add', 'origin', origin,], environment, },);
  await gitStep({ cwd: main, args: ['push', '--quiet', '--set-upstream', 'origin', 'main',], environment, },);
  const worktree = join(path, 'worktree',);
  await gitStep({ cwd: main, args: ['worktree', 'add', '--quiet', '-b', branch, worktree,], environment, },);
  await commitFile({ root: worktree, path: `${branch}.txt`, content: `${branch}\n`, message: `on ${branch}`, environment, },);
  return { root: path, environment, main, origin, worktree, branch, };
}

/**
 The quick-checks stand-in that answers green, calling the given hook on each call.

 @param calls - worktrees the stand-in was called for
 @param onCall - additional step on each call, when the test sets one

 @returns the stand-in runner
 */
function greenChecks({ calls, onCall, }: {
  readonly calls: string[];
  readonly onCall?: (call: number,) => Promise<void>;
},): QuickChecksRunner {
  return async function greenStandIn({ worktree, }: { readonly worktree: string; readonly environment: NodeJS.ProcessEnv; }): Promise<QuickChecksOutcome> {
    calls.push(worktree,);
    if (onCall !== undefined) await onCall(calls.length,);
    return { exitStatus: 0, output: 'stand-in quick checks passed\n', };
  };
}

/**
 The quick-check name of the repository linter row.
 */
const LINT_CHECK_NAME = 'the repository linter over the changed static files and the workflow security check';

/**
 The quick-check name of a unit-test row whose findings cannot be compared safely.
 */
const UNIT_TEST_CHECK_NAME = 'the claims repository Markdown makes about the current tree';

/**
 One linter finding as the linter's JSONL line holds it.

 @param message - the finding's own sentence
 @param filename - repository-relative file the finding is about

 @returns the JSON line
 */
function lintFindingLine({ message, filename, }: { readonly message: string; readonly filename: string; },): string {
  return JSON.stringify({
    message,
    code: 'rust/layout-file-order',
    severity: 'error',
    causes: [],
    filename,
    labels: [{ span: { offset: 0, length: 0, line: 1, column: 1, }, },],
    related: [],
  },);
}

/**
 Writes the log of one red check into the worktree and answers the report, both as the quick-checks command does.

 @param worktree - the worktree the checks ran in
 @param name - the check's name
 @param lines - the lines the check's output holds
 @param seconds - its printed seconds

 @returns the report text
 */
async function redCheckReportOf({ worktree, name, lines, seconds, log = '.cache/quick-checks/0.log', }: { readonly worktree: string; readonly name: string; readonly lines: readonly string[]; readonly seconds: string; readonly log?: string; },): Promise<string> {
  await mkdir(dirname(join(worktree, log,),), { recursive: true, },);
  await writeFile(join(worktree, log,), lines.join('\n',),);
  return [
    'quick checks from aaaa to bbbb',
    `FAILED ${seconds}s ${name}`,
    '  $ node stand-in',
    ...lines.map((line,) => `  ${line}`,),
    `  whole output: ${log}`,
    '',
  ].join('\n',);
}

/**
 A quick-checks report with one passed check.

 @param name - the check's name

 @returns the report text
 */
function passedCheckReportOf(name: string,): string {
  return [
    'quick checks from cccc to dddd',
    `passed 0.1s ${name}`,
    '',
  ].join('\n',);
}

/**
 The last line printed by a landing command.

 @param lines - the lines it printed

 @returns the last line, or an empty string
 */
function lastLineOf(lines: readonly string[],): string {
  return lines.at(-1,) ?? '';
}

/**
 Tells whether a process number no longer names a live process.

 @param pid - process number to look for

 @returns whether the process is gone
 */
function processIsGone(pid: number,): boolean {
  try {
    process.kill(pid, 0,);
    return false;
  }
  catch (error) {
    void String(error,);
    return true;
  }
}

/**
 Waits, bounded, until a process number no longer names a live process.

 @param pid - process number to wait for

 @param deadlineMilliseconds - how long to wait
 */
async function waitUntilProcessGone(pid: number, deadlineMilliseconds = PROCESS_GONE_WAIT_MILLISECONDS,): Promise<void> {
  const deadline = Date.now() + deadlineMilliseconds;
  while (Date.now() < deadline) {
    if (processIsGone(pid,)) return;
    // oxlint-disable-next-line eslint/no-await-in-loop -- each look follows the wait before it.
    await wait(PROCESS_GONE_LOOK_MILLISECONDS,);
  }
  throw new Error(`stand-in child ${String(pid,)} is still running`,);
}

/**
 Source of a small program that waits on a stand-in through `runReadingLines`, until a signal ends it.

 @param moduleUrl - URL of the built testing seam holding `runReadingLines`

 @returns the program's source
 */
function signalCallingProgramScriptOf(moduleUrl: string,): string {
  return `#!/usr/bin/env node
import { runReadingLines } from ${JSON.stringify(moduleUrl,)};
const [standIn, pidsPrefix] = process.argv.slice(2);
process.env.FAKE_SIGNAL_PIDS_PREFIX = pidsPrefix;
await runReadingLines({
  program: process.execPath,
  args: [standIn],
  cwd: process.cwd(),
  environment: process.env,
  onLine: async function never() { return false; },
});
`;
}

/**
 Source of a stand-in that starts a child of its own and keeps both alive until ended.

 @returns the program's source
 */
function signalStandInScriptOf(): string {
  return `#!/usr/bin/env node
import { spawn } from 'node:child_process';
import { writeFile } from 'node:fs/promises';
const child = spawn(process.execPath, ['-e', 'setInterval(() => {}, 1000)'], { stdio: 'ignore' });
const prefix = process.env.FAKE_SIGNAL_PIDS_PREFIX;
await writeFile(prefix + '.stand-in-pid', String(process.pid) + '\\n');
await writeFile(prefix + '.child-pid', String(child.pid) + '\\n');
setTimeout(() => {
  child.kill('SIGKILL');
  process.exit(0);
}, ${String(SIGNAL_STAND_IN_LIFE_MILLISECONDS,)});
setInterval(() => {}, 1000);
`;
}

/**
 Waits, bounded, for the signal stand-in to write its and its child's process numbers.

 @param prefix - path prefix of the two files that hold the process numbers

 @returns the stand-in's and its child's process numbers
 */
async function waitForSignalPids(prefix: string,): Promise<SignalPids> {
  const deadline = Date.now() + SIGNAL_PIDS_WAIT_MILLISECONDS;
  while (Date.now() < deadline) {
    try {
      // oxlint-disable-next-line eslint/no-await-in-loop -- one look reads both process numbers before waiting again.
      const [standInText, childText,] = await Promise.all([
        readFile(`${prefix}.stand-in-pid`, 'utf8',),
        readFile(`${prefix}.child-pid`, 'utf8',),
      ],);
      return {
        standIn: Number(standInText.trim(),),
        child: Number(childText.trim(),),
      };
    }
    catch (error) {
      void String(error,);
      // oxlint-disable-next-line eslint/no-await-in-loop -- each look follows the wait before it.
      await wait(PROCESS_GONE_LOOK_MILLISECONDS,);
    }
  }
  throw new Error('the signal stand-in did not write its process numbers',);
}

/**
 Source of a stand-in quick-checks program that prints one red check as it comes and keeps a child check running.

 @returns the program's source
 */
function streamingQuickChecksScriptOf(): string {
  return `#!/usr/bin/env node
import { spawn } from 'node:child_process';
import { mkdir, writeFile } from 'node:fs/promises';
const args = process.argv.slice(2);
const log = '.cache/quick-checks/0.log';
await mkdir('.cache/quick-checks', { recursive: true });
await writeFile(log, 'stand-in finding\\n');
const child = spawn(process.execPath, ['-e', 'setInterval(() => {}, 1000)'], { stdio: 'ignore' });
const pidFile = process.env.FAKE_QUICK_CHECKS_CHILD_PID ?? 'child-pid.txt';
await writeFile(pidFile, String(child.pid) + '\\n');
process.stdout.write('FAILED 0.1s the stand-in check\\n  $ node stand-in\\n  stand-in finding\\n  whole output: ' + log + '\\n');
if (args.includes('--print-red-early')) {
  setInterval(() => {}, 1000);
} else {
  await new Promise((resolve) => setTimeout(resolve, 1200));
  child.kill('SIGKILL');
  process.exit(1);
}
`;
}

/**
 Asserts that a landing printed `landed <commit>` last and answers the commit.

 @param lines - the lines it printed

 @returns the landed commit
 */
function expectLanded({ lines, }: { readonly lines: readonly string[]; },): string {
  const last = lastLineOf(lines,);
  expect(last.startsWith('landed '),).toBe(true,);
  const commit = last.slice('landed '.length,);
  expect(commit,).toHaveLength(COMMIT_DIGITS,);
  return commit;
}

/**
 Asserts that a landing refused with `not landed: ` and each expected part.

 @param lines - the lines it printed

 @param expected - parts the last line must hold
 */
function expectRefusal({ lines, expected, }: { readonly lines: readonly string[]; readonly expected: readonly string[]; },): void {
  const last = lastLineOf(lines,);
  expect(last.startsWith('not landed: '),).toBe(true,);
  for (const part of expected) expect(last,).toContain(part,);
}

/**
 Runs the landing command in this process and collects its lines.

 @param fixture - the fixture repository

 @param quickChecks - the quick-checks stand-in

 @param message - merge message, defaulting to one

 @param beforeLanding - before-landing command, when the test sets one

 @param deadlineSeconds - origin wait bound, when the test sets one

 @returns the status and printed lines
 */
async function runLanding({ fixture, quickChecks, message = 'Land the branch', beforeLanding, deadlineSeconds, }: {
  readonly fixture: LandingFixture; readonly quickChecks: QuickChecksRunner;
  readonly message?: string; readonly beforeLanding?: string; readonly deadlineSeconds?: number;
},): Promise<{ readonly status: number; readonly lines: readonly string[]; }> {
  const lines: string[] = [];
  const args = [`--worktree=${fixture.worktree}`, `--message=${message}`, ...(beforeLanding === undefined ? [] : [`--before-landing=${beforeLanding}`,]),];
  const status = await runLandingCommand({
    args,
    quickChecks,
    environment: fixture.environment,
    report: (line: string,): void => { lines.push(line,); },
    ...(deadlineSeconds === undefined ? {} : { deadlineSeconds, }),
  },);
  return { status, lines, };
}

//endregion Fixture repository and stand-ins

await describe({
  name: '',
  children: [
    //region The required landing paths

    it({
      name: 'lands a clean branch on main with the merge message and its before-landing command',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'land-a-branch-works-',),);
        const fixture = await layOutLanding({ path: folder.path, branch: 'feature', },);
        const calls: string[] = [];
        const result = await runLanding({
          fixture,
          quickChecks: greenChecks({ calls, },),
          message: 'Land the feature',
          beforeLanding: 'node -e "require(\'node:fs\').writeFileSync(\'before-landing.txt\',\'ran\')"',
        },);
        expect(result.status,).toBe(0,);
        const landed = expectLanded({ lines: result.lines, },);
        expect(await gitStep({ cwd: fixture.origin, args: ['rev-parse', 'main',], environment: fixture.environment, },),).toBe(landed,);
        expect(await gitStep({ cwd: fixture.main, args: ['log', '-1', '--format=%s', 'main',], environment: fixture.environment, },),).toBe('Land the feature',);
        expect(await readFile(join(fixture.main, 'feature.txt',), 'utf8',),).toBe('feature\n',);
        expect(await readFile(join(fixture.worktree, 'before-landing.txt',), 'utf8',),).toBe('ran',);
        expect(calls,).toEqual([fixture.worktree,],);
      },
    },),
    it({
      name: 'takes Git answers from standard output when Git writes a notice to standard error',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'land-a-branch-notice-',),);
        const fixture = await layOutLanding({ path: folder.path, branch: 'feature', },);
        const calls: string[] = [];
        const result = await runLanding({ fixture, quickChecks: greenChecks({ calls, },), },);
        expect(result.status,).toBe(0,);
        const landed = expectLanded({ lines: result.lines, },);
        expect(result.lines[0],).toBe('worktree clean on feature',);
        expect(await gitStep({ cwd: fixture.origin, args: ['rev-parse', 'main',], environment: fixture.environment, },),).toBe(landed,);
      },
    },),
    it({
      name: 'fetches main alone and leaves the branches of others at the origin',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'land-a-branch-main-alone-',),);
        const fixture = await layOutLanding({ path: folder.path, branch: 'feature', },);
        await gitStep({ cwd: fixture.origin, args: ['branch', 'the-branch-of-somebody-else', 'main',], environment: fixture.environment, },);
        const calls: string[] = [];
        const result = await runLanding({ fixture, quickChecks: greenChecks({ calls, },), },);
        expect(result.status,).toBe(0,);
        expectLanded({ lines: result.lines, },);
        expect(await gitStep({
          cwd: fixture.main,
          args: ['for-each-ref', '--format=%(refname)', 'refs/remotes/origin/the-branch-of-somebody-else',],
          environment: fixture.environment,
        },),).toBe('',);
      },
    },),
    it({
      name: 'deletes the landed branch at the origin and leaves the worktree on its local branch',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'land-a-branch-deletes-',),);
        const fixture = await layOutLanding({ path: folder.path, branch: 'feature', },);
        await gitStep({ cwd: fixture.worktree, args: ['push', '--quiet', 'origin', 'feature',], environment: fixture.environment, },);
        const calls: string[] = [];
        const result = await runLanding({ fixture, quickChecks: greenChecks({ calls, },), },);
        expect(result.status,).toBe(0,);
        expectLanded({ lines: result.lines, },);
        expect(await gitStep({ cwd: fixture.origin, args: ['for-each-ref', '--format=%(refname)', 'refs/heads',], environment: fixture.environment, },),).toBe('refs/heads/main',);
        expect(await gitStep({ cwd: fixture.worktree, args: ['rev-parse', '--abbrev-ref', 'HEAD',], environment: fixture.environment, },),).toBe('feature',);
      },
    },),
    it({
      name: 'keeps a branch somebody pushed further while it landed and says so',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'land-a-branch-keeps-',),);
        const fixture = await layOutLanding({ path: folder.path, branch: 'feature', },);
        await gitStep({ cwd: fixture.worktree, args: ['push', '--quiet', 'origin', 'feature',], environment: fixture.environment, },);
        const other = join(folder.path, 'the-clone-of-somebody-else',);
        await gitStep({ cwd: folder.path, args: ['clone', '--quiet', '--branch', 'feature', fixture.origin, other,], environment: fixture.environment, },);
        await commitFile({ root: other, path: 'more.txt', content: 'more\n', message: 'more work', environment: fixture.environment, },);
        const further = await gitStep({ cwd: other, args: ['rev-parse', 'HEAD',], environment: fixture.environment, },);
        const calls: string[] = [];
        const result = await runLanding({
          fixture,
          quickChecks: greenChecks({
            calls,
            onCall: async (): Promise<void> => {
              await gitStep({ cwd: other, args: ['push', '--quiet', 'origin', 'feature',], environment: fixture.environment, },);
            },
          },),
          deadlineSeconds: FURTHER_PUSH_WAIT_SECONDS,
        },);
        expect(result.status,).toBe(0,);
        expect(result.lines.some((line,) => line.startsWith('landed ',)),).toBe(true,);
        expect(lastLineOf(result.lines,),).toBe(`feature stays at the origin: it stands on ${further}, not on the commit that landed`,);
        expect(await gitStep({ cwd: fixture.origin, args: ['rev-parse', 'refs/heads/feature',], environment: fixture.environment, },),).toBe(further,);
      },
    },),
    it({
      name: 'refuses a dirty worktree and names what is in the way',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'land-a-branch-dirty-',),);
        const fixture = await layOutLanding({ path: folder.path, branch: 'feature', },);
        await writeFile(join(fixture.worktree, 'dirty.txt',), 'not committed\n',);
        const calls: string[] = [];
        const result = await runLanding({ fixture, quickChecks: greenChecks({ calls, },), },);
        expect(result.status,).not.toBe(0,);
        expectRefusal({ lines: result.lines, expected: ['the worktree is not clean', 'dirty.txt',], },);
        expect(calls,).toEqual([],);
      },
    },),
    it({
      name: 'refuses a worktree on main',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'land-a-branch-on-main-',),);
        const fixture = await layOutLanding({ path: folder.path, branch: 'feature', },);
        const calls: string[] = [];
        const result = await runLanding({ fixture: { ...fixture, worktree: fixture.main, }, quickChecks: greenChecks({ calls, },), },);
        expect(result.status,).not.toBe(0,);
        expectRefusal({ lines: result.lines, expected: ['on main, not on a branch to land',], },);
      },
    },),
    it({
      name: 'refuses a conflict, names the file, and leaves the merge as Git left it',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'land-a-branch-conflict-',),);
        const fixture = await layOutLanding({ path: folder.path, branch: 'feature', },);
        await commitFile({ root: fixture.worktree, path: 'shared.txt', content: 'feature\n', message: 'branch shared', environment: fixture.environment, },);
        await commitFile({ root: fixture.main, path: 'shared.txt', content: 'main\n', message: 'main shared', environment: fixture.environment, },);
        await gitStep({ cwd: fixture.main, args: ['push', '--quiet', 'origin', 'main',], environment: fixture.environment, },);
        const calls: string[] = [];
        const result = await runLanding({ fixture, quickChecks: greenChecks({ calls, },), },);
        expect(result.status,).not.toBe(0,);
        expectRefusal({ lines: result.lines, expected: ['merge conflict in shared.txt; the merge is left',], },);
        expect(await gitStep({ cwd: fixture.worktree, args: ['status', '--porcelain',], environment: fixture.environment, },),).toContain('shared.txt',);
        expect(calls,).toEqual([],);
      },
    },),
    it({
      name: 'refuses red quick checks and says where the output is',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'land-a-branch-red-checks-',),);
        const fixture = await layOutLanding({ path: folder.path, branch: 'feature', },);
        const result = await runLanding({
          fixture,
          quickChecks: async function redStandIn(): Promise<QuickChecksOutcome> {
            return { exitStatus: 1, output: 'the stand-in check went red\n', };
          },
        },);
        expect(result.status,).not.toBe(0,);
        expectRefusal({ lines: result.lines, expected: ['the quick checks are red; output is', 'quick-checks.log',], },);
        expect(await readFile(join(fixture.worktree, '.cache', 'land-a-branch-on-main', 'quick-checks.log',), 'utf8',),).toContain('the stand-in check went red',);
      },
    },),
    it({
      name: 'lands when every finding of a red check stands on origin/main too and names what it left to main',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'land-a-branch-main-same-',),);
        const askedIn = join(folder.path, 'worktree-commands.txt',);
        const fixture = await layOutLanding({ path: folder.path, branch: 'feature', variables: { FAKE_GIT_WORKTREE_FOLDERS: askedIn, }, },);
        const findingOne = 'The folder package/x/src holds module files but no mod.rs to list them in, so the file `one.rs` is not listed in any top doc.';
        const findingTwo = 'The folder package/y/src holds module files but no mod.rs to list them in, so the file `two.rs` is not listed in any top doc.';
        const extraOnMain = 'The folder package/z/src holds module files but no mod.rs to list them in, so the file `extra.rs` is not listed in any top doc.';
        const calls: string[] = [];
        let mainWorktree = '';
        const result = await runLanding({
          fixture,
          quickChecks: async function redOnBoth({ worktree, base, onlyChecks, }: { readonly worktree: string; readonly environment: NodeJS.ProcessEnv; readonly base?: string; readonly onlyChecks?: readonly string[]; }): Promise<QuickChecksOutcome> {
            calls.push(worktree,);
            if (worktree === fixture.worktree) {
              return {
                exitStatus: 1,
                output: await redCheckReportOf({
                  worktree,
                  name: LINT_CHECK_NAME,
                  seconds: '4.2',
                  lines: [
                    lintFindingLine({ message: findingOne, filename: 'package/x/src/one.rs', },),
                    lintFindingLine({ message: findingTwo, filename: 'package/y/src/two.rs', },),
                    '::error::The lint printed 2 finding(s); 2 error finding(s), so this check fails.',
                  ],
                },),
              };
            }
            mainWorktree = worktree;
            expect(await readFile(join(worktree, 'base.txt',), 'utf8',),).toBe('base\n',);
            const hasFeature = existsSync(join(worktree, 'feature.txt',),);
            expect(hasFeature,).toBe(false,);
            const changed = await gitStep({
              cwd: worktree,
              args: ['diff', '--name-only', base ?? 'HEAD', 'HEAD',],
              environment: fixture.environment,
            },);
            expect(changed,).toBe('feature.txt',);
            expect(onlyChecks,).toEqual([LINT_CHECK_NAME,],);
            return {
              exitStatus: 1,
              output: await redCheckReportOf({
                worktree,
                name: LINT_CHECK_NAME,
                seconds: '0.1',
                lines: [
                  lintFindingLine({ message: findingTwo, filename: 'package/y/src/two.rs', },),
                  lintFindingLine({ message: extraOnMain, filename: 'package/z/src/extra.rs', },),
                  lintFindingLine({ message: findingOne, filename: 'package/x/src/one.rs', },),
                  '::error::The lint printed 3 finding(s); 3 error finding(s), so this check fails.',
                ],
              },),
            };
          },
        },);
        expect(result.status,).toBe(0,);
        const landed = expectLanded({ lines: result.lines, },);
        expect(calls,).toHaveLength(2,);
        expect(mainWorktree,).not.toBe(fixture.worktree,);
        expect(result.lines.some((line,) => line.includes(findingOne,)),).toBe(true,);
        expect(result.lines.some((line,) => line.includes(findingTwo,)),).toBe(true,);
        expect(result.lines.some((line,) => line.includes(extraOnMain,)),).toBe(false,);
        expect(result.lines.filter((line,) => line.includes('not from this branch',)),).toHaveLength(2,);
        expect(await gitStep({ cwd: fixture.origin, args: ['rev-parse', 'main',], environment: fixture.environment, },),).toBe(landed,);
        const worktrees = await gitStep({
          cwd: fixture.main,
          args: ['worktree', 'list', '--porcelain',],
          environment: fixture.environment,
        },);
        expect(worktrees,).toContain(mainWorktree,);
        expect(existsSync(mainWorktree,),).toBe(true,);
        // An add started in the main checkout is a clone of seconds; one started in a linked worktree copies for minutes.
        const commands = (await readFile(askedIn, 'utf8',)).split('\n',);
        expect(commands,).toContain(`add ${fixture.main}`,);
        expect(commands,).not.toContain(`remove ${fixture.main}`,);
      },
    },),
    it({
      name: 'asks main in one standing detached worktree for red checks of two landings without adding another worktree',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'land-a-branch-standing-',),);
        const commandsFile = join(folder.path, 'git-commands.jsonl',);
        const fixture = await layOutLanding({ path: folder.path, branch: 'feature-a', variables: { FAKE_GIT_COMMANDS: commandsFile, }, },);
        const worktreeB = join(folder.path, 'worktree-b',);
        await gitStep({ cwd: fixture.main, args: ['worktree', 'add', '--quiet', '-b', 'feature-b', worktreeB,], environment: fixture.environment, },);
        await commitFile({ root: worktreeB, path: 'feature-b.txt', content: 'feature-b\n', message: 'on feature-b', environment: fixture.environment, },);
        const fixtureB = { ...fixture, worktree: worktreeB, branch: 'feature-b', };
        const shared = 'The folder package/x/src holds module files but no mod.rs to list them in, so the file `shared.rs` is not listed in any top doc.';
        const mainWorktrees: string[] = [];
        async function redOnBoth({ worktree, }: StreamingRequest,): Promise<QuickChecksOutcome> {
          if ((worktree === fixture.worktree) || (worktree === worktreeB)) {
            return {
              exitStatus: 1,
              output: await redCheckReportOf({
                worktree,
                name: LINT_CHECK_NAME,
                seconds: '0.1',
                lines: [lintFindingLine({ message: shared, filename: 'package/x/src/shared.rs', },),],
              },),
            };
          }
          mainWorktrees.push(worktree,);
          return {
            exitStatus: 1,
            output: await redCheckReportOf({
              worktree,
              name: LINT_CHECK_NAME,
              seconds: '0.1',
              lines: [lintFindingLine({ message: shared, filename: 'package/x/src/shared.rs', },),],
            },),
          };
        }
        const first = await runLanding({ fixture, quickChecks: redOnBoth, },);
        expect(first.status,).toBe(0,);
        const second = await runLanding({ fixture: fixtureB, quickChecks: redOnBoth, },);
        expect(second.status,).toBe(0,);
        expect(mainWorktrees,).toHaveLength(2,);
        expect(mainWorktrees[0],).toBe(mainWorktrees[1],);
        const commands = (await readFile(commandsFile, 'utf8',)).trim().split('\n',).map((line,) => JSON.parse(line,) as { args: string[]; cwd: string; },);
        const adds = commands.filter((command,) => (command.args[0] === 'worktree') && (command.args[1] === 'add') && (command.cwd === fixture.main),);
        const detaches = commands.filter((command,) => (command.args[0] === 'checkout') && command.args.includes('--detach',),);
        expect(adds,).toHaveLength(1,);
        expect(detaches.length,).toBeGreaterThan(0,);
        expect(existsSync(mainWorktrees[0] ?? ''),).toBe(true,);
      },
    },),
    it({
      name: 'asks main in a worktree made anew when a lock file changed on main between two landings',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'land-a-branch-standing-lock-',),);
        const commandsFile = join(folder.path, 'git-commands.jsonl',);
        const fixture = await layOutLanding({ path: folder.path, branch: 'feature-a', variables: { FAKE_GIT_COMMANDS: commandsFile, }, },);
        await commitFile({ root: fixture.main, path: 'pnpm-lock.yaml', content: 'lock one\n', message: 'first lock', environment: fixture.environment, },);
        await gitStep({ cwd: fixture.main, args: ['push', '--quiet', 'origin', 'main',], environment: fixture.environment, },);
        const worktreeB = join(folder.path, 'worktree-b',);
        await gitStep({ cwd: fixture.main, args: ['worktree', 'add', '--quiet', '-b', 'feature-b', worktreeB,], environment: fixture.environment, },);
        await commitFile({ root: worktreeB, path: 'feature-b.txt', content: 'feature-b\n', message: 'on feature-b', environment: fixture.environment, },);
        const fixtureB = { ...fixture, worktree: worktreeB, branch: 'feature-b', };
        const shared = 'The folder package/x/src holds module files but no mod.rs to list them in, so the file `shared.rs` is not listed in any top doc.';
        const mainWorktrees: string[] = [];
        const mainLocks: string[] = [];
        async function redOnBoth({ worktree, }: StreamingRequest,): Promise<QuickChecksOutcome> {
          if ((worktree === fixture.worktree) || (worktree === worktreeB)) {
            return {
              exitStatus: 1,
              output: await redCheckReportOf({
                worktree,
                name: LINT_CHECK_NAME,
                seconds: '0.1',
                lines: [lintFindingLine({ message: shared, filename: 'package/x/src/shared.rs', },),],
              },),
            };
          }
          mainWorktrees.push(worktree,);
          mainLocks.push(await readFile(join(worktree, 'pnpm-lock.yaml',), 'utf8',),);
          return {
            exitStatus: 1,
            output: await redCheckReportOf({
              worktree,
              name: LINT_CHECK_NAME,
              seconds: '0.1',
              lines: [lintFindingLine({ message: shared, filename: 'package/x/src/shared.rs', },),],
            },),
          };
        }
        const first = await runLanding({ fixture, quickChecks: redOnBoth, },);
        expect(first.status,).toBe(0,);
        await commitFile({ root: fixture.main, path: 'pnpm-lock.yaml', content: 'lock two\n', message: 'second lock', environment: fixture.environment, },);
        await gitStep({ cwd: fixture.main, args: ['push', '--quiet', 'origin', 'main',], environment: fixture.environment, },);
        const second = await runLanding({ fixture: fixtureB, quickChecks: redOnBoth, },);
        expect(second.status,).toBe(0,);
        expect(mainWorktrees,).toHaveLength(2,);
        expect(mainLocks,).toEqual(['lock one\n', 'lock two\n',],);
        const commands = (await readFile(commandsFile, 'utf8',)).trim().split('\n',).map((line,) => JSON.parse(line,) as { args: string[]; cwd: string; },);
        const adds = commands.filter((command,) => (command.args[0] === 'worktree') && (command.args[1] === 'add') && (command.cwd === fixture.main),);
        const removals = commands.filter((command,) => (command.args[0] === 'worktree') && (command.args[1] === 'remove'),);
        expect(adds,).toHaveLength(2,);
        expect(removals,).toHaveLength(1,);
        expect(removals[0]?.args,).toEqual(['worktree', 'remove', mainWorktrees[0] ?? '',],);
      },
    },),
    it({
      name: 'adds the standing worktree anew when its registered folder is gone',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'land-a-branch-standing-gone-',),);
        const commandsFile = join(folder.path, 'git-commands.jsonl',);
        const fixture = await layOutLanding({ path: folder.path, branch: 'feature-a', variables: { FAKE_GIT_COMMANDS: commandsFile, }, },);
        const worktreeB = join(folder.path, 'worktree-b',);
        await gitStep({ cwd: fixture.main, args: ['worktree', 'add', '--quiet', '-b', 'feature-b', worktreeB,], environment: fixture.environment, },);
        await commitFile({ root: worktreeB, path: 'feature-b.txt', content: 'feature-b\n', message: 'on feature-b', environment: fixture.environment, },);
        const fixtureB = { ...fixture, worktree: worktreeB, branch: 'feature-b', };
        const shared = 'The folder package/x/src holds module files but no mod.rs to list them in, so the file `shared.rs` is not listed in any top doc.';
        const mainWorktrees: string[] = [];
        async function redOnBoth({ worktree }: StreamingRequest,): Promise<QuickChecksOutcome> {
          if ((worktree === fixture.worktree) || (worktree === worktreeB)) {
            return {
              exitStatus: 1,
              output: await redCheckReportOf({
                worktree,
                name: LINT_CHECK_NAME,
                seconds: '0.1',
                lines: [lintFindingLine({ message: shared, filename: 'package/x/src/shared.rs', },),],
              },),
            };
          }
          mainWorktrees.push(worktree,);
          return {
            exitStatus: 1,
            output: await redCheckReportOf({
              worktree,
              name: LINT_CHECK_NAME,
              seconds: '0.1',
              lines: [lintFindingLine({ message: shared, filename: 'package/x/src/shared.rs', },),],
            },),
          };
        }
        const first = await runLanding({ fixture, quickChecks: redOnBoth, },);
        expect(first.status,).toBe(0,);
        const gone = mainWorktrees[0] ?? '';
        await rm(gone, { recursive: true, },);
        const second = await runLanding({ fixture: fixtureB, quickChecks: redOnBoth, },);
        expect(second.status,).toBe(0,);
        expect(mainWorktrees,).toEqual([gone, gone,],);
        expect(existsSync(gone,),).toBe(true,);
        const commands = (await readFile(commandsFile, 'utf8',)).trim().split('\n',).map((line,) => JSON.parse(line,) as { args: string[]; cwd: string; },);
        const adds = commands.filter((command,) => (command.args[0] === 'worktree') && (command.args[1] === 'add') && (command.cwd === fixture.main),);
        const prunes = commands.filter((command,) => (command.args[0] === 'worktree') && (command.args[1] === 'prune'),);
        expect(adds,).toHaveLength(2,);
        expect(prunes.length,).toBeGreaterThan(0,);
      },
    },),
    it({
      name: 'refuses to ask main in a standing worktree somebody changed and leaves their file as it is',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'land-a-branch-standing-dirty-',),);
        const fixture = await layOutLanding({ path: folder.path, branch: 'feature-a', },);
        const worktreeB = join(folder.path, 'worktree-b',);
        await gitStep({ cwd: fixture.main, args: ['worktree', 'add', '--quiet', '-b', 'feature-b', worktreeB,], environment: fixture.environment, },);
        await commitFile({ root: worktreeB, path: 'feature-b.txt', content: 'feature-b\n', message: 'on feature-b', environment: fixture.environment, },);
        const fixtureB = { ...fixture, worktree: worktreeB, branch: 'feature-b', };
        const shared = 'The folder package/x/src holds module files but no mod.rs to list them in, so the file `shared.rs` is not listed in any top doc.';
        const onlyBranch = 'The folder package/x/src holds module files but no mod.rs to list them in, so the file `branch.rs` is not listed in any top doc.';
        let mainWorktree = '';
        let branchRun = 0;
        let secondMainCalls = 0;
        const result = await runLanding({
          fixture,
          quickChecks: async function firstRedOnMainThenBranchOnly({ worktree, }: { readonly worktree: string; readonly environment: NodeJS.ProcessEnv; }): Promise<QuickChecksOutcome> {
            if (worktree === fixture.worktree) {
              return {
                exitStatus: 1,
                output: await redCheckReportOf({
                  worktree,
                  name: LINT_CHECK_NAME,
                  seconds: '0.1',
                  lines: [lintFindingLine({ message: shared, filename: 'package/x/src/shared.rs', },),],
                },),
              };
            }
            mainWorktree = worktree;
            return {
              exitStatus: 1,
              output: await redCheckReportOf({
                worktree,
                name: LINT_CHECK_NAME,
                seconds: '0.1',
                lines: [lintFindingLine({ message: shared, filename: 'package/x/src/shared.rs', },),],
              },),
            };
          },
        },);
        expect(result.status,).toBe(0,);
        await writeFile(join(mainWorktree, 'base.txt',), 'somebody changed this\n',);
        const oldMain = await gitStep({ cwd: fixture.origin, args: ['rev-parse', 'main',], environment: fixture.environment, },);
        const second = await runLanding({
          fixture: fixtureB,
          quickChecks: async function secondBranchOnly({ worktree, }: { readonly worktree: string; readonly environment: NodeJS.ProcessEnv; }): Promise<QuickChecksOutcome> {
            branchRun += 1;
            if (worktree === fixtureB.worktree) {
              return {
                exitStatus: 1,
                output: await redCheckReportOf({
                  worktree,
                  name: LINT_CHECK_NAME,
                  seconds: '0.1',
                  lines: [lintFindingLine({ message: onlyBranch, filename: 'package/x/src/branch.rs', },),],
                },),
              };
            }
            secondMainCalls += 1;
            return { exitStatus: 0, output: passedCheckReportOf(LINT_CHECK_NAME,), };
          },
        },);
        expect(second.status,).not.toBe(0,);
        expect(secondMainCalls,).toBe(0,);
        expectRefusal({ lines: second.lines, expected: ['the quick checks are red; output is', 'quick-checks.log',], },);
        expect(branchRun,).toBe(1,);
        const refusedOutput = second.lines.join('\n',);
        expect(refusedOutput,).toContain(mainWorktree,);
        expect(refusedOutput,).toContain('base.txt',);
        expect(refusedOutput,).toContain("red check counts as the branch's own",);
        expect(refusedOutput,).toContain(`git worktree remove --force ${mainWorktree}`,);
        expect(await readFile(join(mainWorktree, 'base.txt',), 'utf8',),).toBe('somebody changed this\n',);
        expect(await gitStep({ cwd: fixture.origin, args: ['rev-parse', 'main',], environment: fixture.environment, },),).toBe(oldMain,);
      },
    },),
    it({
      name: 'refuses a finding only the branch has when main is green',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'land-a-branch-only-green-main-',),);
        const fixture = await layOutLanding({ path: folder.path, branch: 'feature', },);
        const oldMain = await gitStep({ cwd: fixture.origin, args: ['rev-parse', 'main',], environment: fixture.environment, },);
        const branchOnly = 'The folder package/x/src holds module files but no mod.rs to list them in, so the file `branch.rs` is not listed in any top doc.';
        const calls: string[] = [];
        const result = await runLanding({
          fixture,
          quickChecks: async function redOnBranch({ worktree, }: { readonly worktree: string; readonly environment: NodeJS.ProcessEnv; }): Promise<QuickChecksOutcome> {
            calls.push(worktree,);
            if (worktree === fixture.worktree) {
              return {
                exitStatus: 1,
                output: await redCheckReportOf({
                  worktree,
                  name: LINT_CHECK_NAME,
                  seconds: '1.0',
                  lines: [
                    lintFindingLine({ message: branchOnly, filename: 'package/x/src/branch.rs', },),
                  ],
                },),
              };
            }
            return { exitStatus: 0, output: passedCheckReportOf(LINT_CHECK_NAME,), };
          },
        },);
        expect(result.status,).not.toBe(0,);
        expectRefusal({ lines: result.lines, expected: ['the quick checks are red; output is', 'quick-checks.log',], },);
        expect(calls,).toHaveLength(2,);
        expect(result.lines.some((line,) => line.includes('not from this branch',)),).toBe(false,);
        expect(await gitStep({ cwd: fixture.origin, args: ['rev-parse', 'main',], environment: fixture.environment, },),).toBe(oldMain,);
      },
    },),
    it({
      name: 'refuses a finding only the branch has even when main is red with another one',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'land-a-branch-only-red-main-',),);
        const fixture = await layOutLanding({ path: folder.path, branch: 'feature', },);
        const oldMain = await gitStep({ cwd: fixture.origin, args: ['rev-parse', 'main',], environment: fixture.environment, },);
        const shared = 'The folder package/x/src holds module files but no mod.rs to list them in, so the file `shared.rs` is not listed in any top doc.';
        const branchOnly = 'The folder package/x/src holds module files but no mod.rs to list them in, so the file `branch.rs` is not listed in any top doc.';
        const mainOnly = 'The folder package/y/src holds module files but no mod.rs to list them in, so the file `main.rs` is not listed in any top doc.';
        const calls: string[] = [];
        const result = await runLanding({
          fixture,
          quickChecks: async function redOnBoth({ worktree, }: { readonly worktree: string; readonly environment: NodeJS.ProcessEnv; }): Promise<QuickChecksOutcome> {
            calls.push(worktree,);
            if (worktree === fixture.worktree) {
              return {
                exitStatus: 1,
                output: await redCheckReportOf({
                  worktree,
                  name: LINT_CHECK_NAME,
                  seconds: '1.0',
                  lines: [
                    lintFindingLine({ message: shared, filename: 'package/x/src/shared.rs', },),
                    lintFindingLine({ message: branchOnly, filename: 'package/x/src/branch.rs', },),
                  ],
                },),
              };
            }
            return {
              exitStatus: 1,
              output: await redCheckReportOf({
                worktree,
                name: LINT_CHECK_NAME,
                seconds: '0.2',
                lines: [
                  lintFindingLine({ message: shared, filename: 'package/x/src/shared.rs', },),
                  lintFindingLine({ message: mainOnly, filename: 'package/y/src/main.rs', },),
                ],
              },),
            };
          },
        },);
        expect(result.status,).not.toBe(0,);
        expectRefusal({ lines: result.lines, expected: ['the quick checks are red; output is', 'quick-checks.log', 'only this branch prints', 'branch.rs',], },);
        expect(calls,).toHaveLength(2,);
        expect(result.lines.some((line,) => line.includes('not from this branch',)),).toBe(false,);
        expect(await gitStep({ cwd: fixture.origin, args: ['rev-parse', 'main',], environment: fixture.environment, },),).toBe(oldMain,);
      },
    },),
    it({
      name: 'leaves a finding to the origin/main the branch holds when origin/main mends it while the checks run',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'land-a-branch-main-mends-',),);
        const fixture = await layOutLanding({ path: folder.path, branch: 'feature', },);
        const shared = 'The folder package/x/src holds module files but no mod.rs to list them in, so the file `shared.rs` is not listed in any top doc.';
        const result = await runLanding({
          fixture,
          quickChecks: async function redWhereNotMended({ worktree, }: { readonly worktree: string; readonly environment: NodeJS.ProcessEnv; }): Promise<QuickChecksOutcome> {
            if (worktree === fixture.worktree) {
              await commitFile({ root: fixture.main, path: 'doc/mended.md', content: 'mended\n', message: 'mend it', environment: fixture.environment, },);
              await gitStep({ cwd: fixture.main, args: ['push', '--quiet', 'origin', 'main',], environment: fixture.environment, },);
            }
            const files = await gitStep({ cwd: worktree, args: ['ls-files',], environment: fixture.environment, },);
            return {
              exitStatus: 1,
              output: await redCheckReportOf({
                worktree,
                name: LINT_CHECK_NAME,
                seconds: '0.2',
                lines: files.includes('doc/mended.md',) ? ['something else is red here',] : [lintFindingLine({ message: shared, filename: 'package/x/src/shared.rs', },),],
              },),
            };
          },
        },);
        expect(result.status,).toBe(0,);
        expectLanded({ lines: result.lines, },);
        expect(result.lines.some((line,) => line.includes('shared.rs',)),).toBe(true,);
      },
    },),
    it({
      name: 'lands when a check with no parser has the same line on origin/main with its path and duration taken out, whatever it says of its progress',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'land-a-branch-line-check-',),);
        const fixture = await layOutLanding({ path: folder.path, branch: 'feature', },);
        const calls: string[] = [];
        let mainWorktree = '';
        const lineOf = (worktree: string, duration: string,): string => `[error] [2026-12-31T11:39:19.339Z] ${worktree}/package/x/file.ts failed in ${duration}`;
        const result = await runLanding({
          fixture,
          quickChecks: async function redOnBoth({ worktree, }: { readonly worktree: string; readonly environment: NodeJS.ProcessEnv; }): Promise<QuickChecksOutcome> {
            calls.push(worktree,);
            if (worktree === fixture.worktree) {
              return {
                exitStatus: 1,
                output: await redCheckReportOf({
                  worktree,
                  name: UNIT_TEST_CHECK_NAME,
                  seconds: '1.0',
                  lines: [
                    lineOf(worktree, '12ms',),
                    'BUILD files: Pants read them all and lists 12 targets',
                    'quick check passed: package/x/src/a-check-only-this-branch-needs.unit.test.ts',
                    'test tasks: of 12 tasks a job runs 11, and the rest are listed with what keeps them out',
                    '08:46:17.12 [INFO] Shutdown completed: "pants_run_of_the_branch"',
                    'monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/r/.claude/worktrees/b" is still owed; the first command run in that worktree makes it, and this command does not wait for it.',
                    'monochromatic-git-policy-cli: the stage "/r/.claude/worktrees/.stage" was left by an interrupted `git worktree add` and was not changed.',
                  ],
                },),
              };
            }
            mainWorktree = worktree;
            return {
              exitStatus: 1,
              output: await redCheckReportOf({
                worktree,
                name: UNIT_TEST_CHECK_NAME,
                seconds: '0.2',
                lines: [
                  lineOf(worktree, '3ms',),
                  'BUILD files: the range changed no BUILD file and not pants.toml, so Pants was not asked to read them',
                ],
              },),
            };
          },
        },);
        expect(result.status,).toBe(0,);
        expectLanded({ lines: result.lines, },);
        expect(calls,).toHaveLength(2,);
        expect(result.lines.filter((line,) => line.includes('not from this branch',)),).toHaveLength(1,);
        expect(result.lines.some((line,) => line.includes('package/x/file.ts',)),).toBe(true,);
        expect(result.lines.some((line,) => line.includes(fixture.worktree,)),).toBe(false,);
        expect(result.lines.some((line,) => line.includes(mainWorktree,)),).toBe(false,);
      },
    },),
    it({
      name: 'refuses red before-landing output and says where the output is',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'land-a-branch-red-before-',),);
        const fixture = await layOutLanding({ path: folder.path, branch: 'feature', },);
        const calls: string[] = [];
        const result = await runLanding({
          fixture,
          quickChecks: greenChecks({ calls, },),
          beforeLanding: String.raw`node -e "process.stdout.write('before red\n'); process.exit(1)"`,
        },);
        expect(result.status,).not.toBe(0,);
        expectRefusal({ lines: result.lines, expected: ['--before-landing failed; output is', 'before-landing.log',], },);
        expect(await readFile(join(fixture.worktree, '.cache', 'land-a-branch-on-main', 'before-landing.log',), 'utf8',),).toContain('before red',);
      },
    },),
    it({
      name: 'runs the checks again when main moved a root file and the branch also changes the root',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'land-a-branch-code-move-',),);
        const fixture = await layOutLanding({ path: folder.path, branch: 'feature', },);
        const calls: string[] = [];
        const result = await runLanding({
          fixture,
          quickChecks: greenChecks({
            calls,
            onCall: async (call: number,): Promise<void> => {
              if (call !== 1) return;
              await commitFile({ root: fixture.main, path: 'main-code.ts', content: 'export const moved = true;\n', message: 'main code', environment: fixture.environment, },);
              await gitStep({ cwd: fixture.main, args: ['push', '--quiet', 'origin', 'main',], environment: fixture.environment, },);
            },
          },),
        },);
        expect(result.status,).toBe(0,);
        expectLanded({ lines: result.lines, },);
        expect(calls,).toHaveLength(2,);
        expect(result.lines.some((line,) => line.includes('checks passed again',)),).toBe(true,);
        expect(await readFile(join(fixture.main, 'main-code.ts',), 'utf8',),).toContain('moved',);
      },
    },),
    it({
      name: 'leaves the checks alone when main moved only documentation pages',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'land-a-branch-pages-move-',),);
        const fixture = await layOutLanding({ path: folder.path, branch: 'feature', },);
        const calls: string[] = [];
        const result = await runLanding({
          fixture,
          quickChecks: greenChecks({
            calls,
            onCall: async (call: number,): Promise<void> => {
              if (call !== 1) return;
              await commitFile({ root: fixture.main, path: 'doc/page.md', content: '# Page\n', message: 'main page', environment: fixture.environment, },);
              await gitStep({ cwd: fixture.main, args: ['push', '--quiet', 'origin', 'main',], environment: fixture.environment, },);
            },
          },),
        },);
        expect(result.status,).toBe(0,);
        expectLanded({ lines: result.lines, },);
        expect(calls,).toHaveLength(1,);
        expect(result.lines.some((line,) => line.includes('doc pages only',)),).toBe(true,);
        expect(await readFile(join(fixture.main, 'doc', 'page.md',), 'utf8',),).toBe('# Page\n',);
      },
    },),
    it({
      name: 'does not run the checks again when main moved in another package than the branch changed',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'land-a-branch-other-package-',),);
        const fixture = await layOutLanding({ path: folder.path, branch: 'feature', },);
        await commitFile({ root: fixture.worktree, path: 'package/alpha/one/branch.txt', content: 'branch\n', message: 'branch package', environment: fixture.environment, },);
        const calls: string[] = [];
        const result = await runLanding({
          fixture,
          quickChecks: greenChecks({
            calls,
            onCall: async (call: number,): Promise<void> => {
              if (call !== 1) return;
              await commitFile({ root: fixture.main, path: 'package/beta/two/main.txt', content: 'main\n', message: 'main other package', environment: fixture.environment, },);
              await gitStep({ cwd: fixture.main, args: ['push', '--quiet', 'origin', 'main',], environment: fixture.environment, },);
            },
          },),
        },);
        expect(result.status,).toBe(0,);
        expectLanded({ lines: result.lines, },);
        expect(calls,).toHaveLength(1,);
        expect(result.lines.some((line,) => line.includes('main moved in other packages; checks not run again',)),).toBe(true,);
        expect(await readFile(join(fixture.main, 'package', 'beta', 'two', 'main.txt',), 'utf8',),).toBe('main\n',);
      },
    },),
    it({
      name: 'runs the checks again when main moved in the same package the branch changed',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'land-a-branch-same-package-',),);
        const fixture = await layOutLanding({ path: folder.path, branch: 'feature', },);
        await commitFile({ root: fixture.worktree, path: 'package/alpha/one/branch.txt', content: 'branch\n', message: 'branch package', environment: fixture.environment, },);
        const calls: string[] = [];
        const result = await runLanding({
          fixture,
          quickChecks: greenChecks({
            calls,
            onCall: async (call: number,): Promise<void> => {
              if (call !== 1) return;
              await commitFile({ root: fixture.main, path: 'package/alpha/one/main.txt', content: 'main\n', message: 'main same package', environment: fixture.environment, },);
              await gitStep({ cwd: fixture.main, args: ['push', '--quiet', 'origin', 'main',], environment: fixture.environment, },);
            },
          },),
        },);
        expect(result.status,).toBe(0,);
        expectLanded({ lines: result.lines, },);
        expect(calls,).toHaveLength(2,);
        expect(result.lines.some((line,) => line.includes('checks passed again',)),).toBe(true,);
        expect(await readFile(join(fixture.main, 'package', 'alpha', 'one', 'main.txt',), 'utf8',),).toBe('main\n',);
      },
    },),
    it({
      name: 'lets two landings run one after the other without overlapping their merges',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'land-a-branch-two-',),);
        const eventsFile = join(folder.path, 'merge-events.txt',);
        const fixture = await layOutLanding({ path: folder.path, branch: 'feature-a', variables: { FAKE_GIT_MERGE_EVENTS: eventsFile, }, },);
        const worktreeB = join(folder.path, 'worktree-b',);
        await gitStep({ cwd: fixture.main, args: ['worktree', 'add', '--quiet', '-b', 'feature-b', worktreeB,], environment: fixture.environment, },);
        await commitFile({ root: worktreeB, path: 'feature-b.txt', content: 'feature-b\n', message: 'on feature-b', environment: fixture.environment, },);
        const fixtureB = { ...fixture, worktree: worktreeB, branch: 'feature-b', };
        const bothChecking = Promise.withResolvers<void>();
        const entered = { count: 0, };
        const sharedChecks = greenChecks({
          calls: [],
          onCall: async function waitForBoth(): Promise<void> {
            entered.count += 1;
            if (entered.count === 2) bothChecking.resolve();
            await bothChecking.promise;
          },
        },);
        const [first, second] = await Promise.all([
          runLanding({ fixture, quickChecks: sharedChecks, },),
          runLanding({ fixture: fixtureB, quickChecks: sharedChecks, },),
        ],);
        expect(first.status,).toBe(0,);
        expect(second.status,).toBe(0,);
        expectLanded({ lines: first.lines, },);
        expectLanded({ lines: second.lines, },);
        expect(await readFile(eventsFile, 'utf8',),).toBe('start\nend\nstart\nend\n',);
        expect(await readFile(join(fixture.main, 'feature-a.txt',), 'utf8',),).toBe('feature-a\n',);
        expect(await readFile(join(fixture.main, 'feature-b.txt',), 'utf8',),).toBe('feature-b\n',);
      },
    },),

    it({
      name: 'waits for origin/main to hold the branch head and reports the merge commit that brought it',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'land-a-branch-delayed-merge-',),);
        const fixture = await layOutLanding({ path: folder.path, branch: 'feature', variables: { FAKE_GIT_DELAY_MERGE: '1', }, },);
        const oldMain = await gitStep({ cwd: fixture.main, args: ['rev-parse', 'HEAD',], environment: fixture.environment, },);
        const branchHead = await gitStep({ cwd: fixture.worktree, args: ['rev-parse', 'HEAD',], environment: fixture.environment, },);
        const calls: string[] = [];
        const result = await runLanding({ fixture, quickChecks: greenChecks({ calls, },), message: 'Land with delayed merge', },);
        expect(result.status,).toBe(0,);
        const landed = expectLanded({ lines: result.lines, },);
        const deadline = Date.now() + ORIGIN_WAIT_MILLISECONDS;
        while (Date.now() < deadline) {
          // oxlint-disable-next-line eslint/no-await-in-loop -- each look follows the previous one and its wait.
          await gitStep({ cwd: fixture.main, args: ['fetch', '--quiet', 'origin', 'main',], environment: fixture.environment, },);
          // oxlint-disable-next-line eslint/no-await-in-loop -- the ancestry question follows the fetch before it.
          const contains = await run({ program: standingGitProgram, args: ['merge-base', '--is-ancestor', branchHead, 'origin/main',], cwd: fixture.main, environment: fixture.environment, },);
          if (contains.exitStatus === 0) break;
          // oxlint-disable-next-line eslint/no-await-in-loop -- the wait between two looks is the point of the loop.
          await wait(ORIGIN_LOOK_MILLISECONDS,);
        }
        expect(landed,).not.toBe(oldMain,);
        expect(await gitStep({ cwd: fixture.origin, args: ['rev-parse', 'main',], environment: fixture.environment, },),).toBe(landed,);
        expect(await gitStep({ cwd: fixture.main, args: ['log', '-1', '--format=%s', landed,], environment: fixture.environment, },),).toBe('Land with delayed merge',);
        expect(await gitStep({ cwd: fixture.main, args: ['merge-base', '--is-ancestor', branchHead, landed,], environment: fixture.environment, },),).toBe('',);
      },
    },),

    it({
      name: 'ends at a branch-only red check while another check still runs, names every red check and its log, and ends the other check',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'land-a-branch-early-red-',),);
        const fixture = await layOutLanding({ path: folder.path, branch: 'feature', },);
        const findingOne = 'The folder package/x/src holds module files but no mod.rs to list them in, so the file `one.rs` is not listed in any top doc.';
        const findingTwo = 'The folder package/y/src holds module files but no mod.rs to list them in, so the file `two.rs` is not listed in any top doc.';
        const mainComparisons: (readonly string[])[] = [];
        let otherCheckRunning = false;
        let otherCheckEnded = false;
        const result = await runLanding({
          fixture,
          quickChecks: async function streaming(request: StreamingRequest,): Promise<QuickChecksOutcome> {
            const { worktree, onlyChecks, onRed, } = request;
            if (worktree !== fixture.worktree) {
              mainComparisons.push(onlyChecks ?? [],);
              return { exitStatus: 0, output: passedCheckReportOf(onlyChecks?.[0] ?? LINT_CHECK_NAME,), };
            }
            if (onRed === undefined) throw new Error('the landing did not read red checks as they come',);
            const reportOne = await redCheckReportOf({
              worktree,
              name: LINT_CHECK_NAME,
              seconds: '0.1',
              log: '.cache/quick-checks/0.log',
              lines: [lintFindingLine({ message: findingOne, filename: 'package/x/src/one.rs', },),],
            },);
            const reportTwo = await redCheckReportOf({
              worktree,
              name: UNIT_TEST_CHECK_NAME,
              seconds: '0.1',
              log: '.cache/quick-checks/1.log',
              lines: [lintFindingLine({ message: findingTwo, filename: 'package/y/src/two.rs', },),],
            },);
            otherCheckRunning = true;
            const stop = await onRed(reportOne,);
            if (stop) {
              otherCheckEnded = true;
              otherCheckRunning = false;
            }
            return { exitStatus: 1, output: reportOne + reportTwo, };
          },
        },);
        expect(result.status,).not.toBe(0,);
        expectRefusal({
          lines: result.lines,
          expected: [
            LINT_CHECK_NAME,
            UNIT_TEST_CHECK_NAME,
            '.cache/quick-checks/0.log',
            '.cache/quick-checks/1.log',
            'only this branch prints',
          ],
        },);
        expect(otherCheckRunning,).toBe(false,);
        expect(otherCheckEnded,).toBe(true,);
        expect(mainComparisons,).toEqual([[LINT_CHECK_NAME,],],);
        expect(await readFile(join(fixture.worktree, '.cache', 'quick-checks', '0.log',), 'utf8',),).toContain('one.rs',);
        expect(await readFile(join(fixture.worktree, '.cache', 'quick-checks', '1.log',), 'utf8',),).toContain('two.rs',);
        const quickLog = await readFile(join(fixture.worktree, '.cache', 'land-a-branch-on-main', 'quick-checks.log',), 'utf8',);
        expect(quickLog,).toContain('whole output: .cache/quick-checks/0.log',);
        expect(quickLog,).toContain('whole output: .cache/quick-checks/1.log',);
        expect(result.lines.some((line,) => line.includes('not from this branch',)),).toBe(false,);
      },
    },),
    it({
      name: 'keeps waiting after a red check that is red on origin/main too and lands when the rest pass',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'land-a-branch-stream-main-red-',),);
        const fixture = await layOutLanding({ path: folder.path, branch: 'feature', },);
        const shared = 'The folder package/x/src holds module files but no mod.rs to list them in, so the file `shared.rs` is not listed in any top doc.';
        const mainComparisons: (readonly string[])[] = [];
        let otherCheckRunning = false;
        let otherCheckFinished = false;
        let stopAnswer = true;
        const result = await runLanding({
          fixture,
          quickChecks: async function streaming(request: StreamingRequest,): Promise<QuickChecksOutcome> {
            const { worktree, onlyChecks, onRed, } = request;
            if (worktree !== fixture.worktree) {
              mainComparisons.push(onlyChecks ?? [],);
              return {
                exitStatus: 1,
                output: await redCheckReportOf({
                  worktree,
                  name: LINT_CHECK_NAME,
                  seconds: '0.1',
                  lines: [lintFindingLine({ message: shared, filename: 'package/x/src/shared.rs', },),],
                },),
              };
            }
            if (onRed === undefined) throw new Error('the landing did not read red checks as they come',);
            const branchReport = await redCheckReportOf({
              worktree,
              name: LINT_CHECK_NAME,
              seconds: '0.1',
              lines: [lintFindingLine({ message: shared, filename: 'package/x/src/shared.rs', },),],
            },);
            otherCheckRunning = true;
            stopAnswer = await onRed(branchReport,);
            otherCheckRunning = false;
            otherCheckFinished = true;
            return { exitStatus: 1, output: branchReport + passedCheckReportOf('the second stand-in check',), };
          },
        },);
        expect(result.status,).toBe(0,);
        expectLanded({ lines: result.lines, },);
        expect(stopAnswer,).toBe(false,);
        expect(otherCheckRunning,).toBe(false,);
        expect(otherCheckFinished,).toBe(true,);
        expect(mainComparisons,).toEqual([[LINT_CHECK_NAME,],],);
        expect(result.lines.some((line,) => line.includes(shared,)),).toBe(true,);
        expect(result.lines.filter((line,) => line.includes('not from this branch',)),).toHaveLength(1,);
      },
    },),
    it({
      name: 'ends the checks and itself by the same SIGINT, SIGTERM or SIGHUP when that signal arrives',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'quick-checks-signal-',),);
        const home = join(folder.path, 'home',);
        const runtime = join(folder.path, 'runtime',);
        const temporary = join(folder.path, 'tmp',);
        await Promise.all([
          mkdir(home, { recursive: true, },),
          mkdir(runtime, { recursive: true, },),
          mkdir(temporary, { recursive: true, },),
        ],);
        const environment = environmentACheckChildIsGiven({
          folder: folder.path,
          home,
          runtime,
          temporary,
        },);
        const moduleUrl = new URL('../dist/final/node/land-a-branch-testing.mjs', import.meta.url,).href;
        const parentPath = join(folder.path, 'signal-caller.mjs',);
        const standInPath = join(folder.path, 'signal-stand-in.mjs',);
        await writeFile(parentPath, signalCallingProgramScriptOf(moduleUrl,),);
        await writeFile(standInPath, signalStandInScriptOf(),);
        await Promise.all((['SIGINT', 'SIGTERM', 'SIGHUP',] as const).map(async function oneSignal(signal,) {
          const directory = join(folder.path, signal,);
          await mkdir(directory, { recursive: true, },);
          const prefix = join(directory, 'pids',);
          const parent = spawn(process.execPath, [parentPath, standInPath, prefix,], {
            cwd: directory,
            env: environment,
            stdio: 'ignore',
          },);
          const closed = once(parent, 'close',);
          const parentPid = parent.pid;
          if (parentPid === undefined) throw new Error('the signal-calling stand-in program did not start',);
          const pids = await waitForSignalPids(prefix,);
          process.kill(parentPid, signal,);
          const [code, seenSignal,] = await closed as readonly unknown[];
          await using _cleanup = {
            async [Symbol.asyncDispose]() {
              if (!processIsGone(pids.child,)) process.kill(pids.child, 'SIGKILL',);
              if (!processIsGone(pids.standIn,)) process.kill(pids.standIn, 'SIGKILL',);
            },
          };
          expect(code,).toBe(null,);
          expect(seenSignal,).toBe(signal,);
          await waitUntilProcessGone(pids.child, SIGNAL_GONE_WAIT_MILLISECONDS,);
          await waitUntilProcessGone(pids.standIn, SIGNAL_GONE_WAIT_MILLISECONDS,);
          expect(processIsGone(pids.child,),).toBe(true,);
          expect(processIsGone(pids.standIn,),).toBe(true,);
        },),);
      },
      timeout: 30_000,
    },),
    it({
      name: 'reads red quick-check lines as they come and ends the whole process group, child included',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'quick-checks-stream-kill-',),);
        const pidFile = join(folder.path, 'stand-in-child-pid.txt',);
        const fixture = await layOutLanding({
          path: join(folder.path, 'fixture',),
          branch: 'feature',
          variables: { FAKE_QUICK_CHECKS_CHILD_PID: pidFile, },
        },);
        const scriptWorktree = join(folder.path, 'script-worktree',);
        const scriptPath = join(scriptWorktree, 'package', 'monorepo-task', 'core-exec', 'src', 'quick-checks-before-main.ts',);
        await mkdir(dirname(scriptPath,), { recursive: true, },);
        await writeFile(scriptPath, streamingQuickChecksScriptOf(),);
        const reports: string[] = [];
        const outcome = await runQuickChecksBeforeMain({
          worktree: fixture.worktree,
          environment: fixture.environment,
          scriptWorktree,
          onRed: async function stopAtRed(report: string,): Promise<boolean> {
            reports.push(report,);
            return true;
          },
        },);
        expect(reports,).toHaveLength(1,);
        expect(reports[0],).toContain('the stand-in check',);
        expect(outcome.output,).toContain('the stand-in check',);
        const pid = Number((await readFile(pidFile, 'utf8',)).trim(),);
        await waitUntilProcessGone(pid,);
        expect(processIsGone(pid,),).toBe(true,);
      },
      timeout: 20_000,
    },),

    //endregion The required landing paths

    //region Refusals that need no check

    it({
      name: 'refuses a missing argument with a not-landed line',
      fn: async () => {
        const lines: string[] = [];
        const status = await runLandingCommand({
          args: ['--worktree=/nowhere',],
          quickChecks: async function never(): Promise<QuickChecksOutcome> { return { exitStatus: 0, output: '', }; },
          environment: process.env,
          report: (line: string,): void => { lines.push(line,); },
        },);
        expect(status,).not.toBe(0,);
        expectRefusal({ lines, expected: ['usage:',], },);
      },
    },),
    it({
      name: 'refuses when origin/main did not hold the merge within the bound',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'land-a-branch-no-origin-',),);
        const fixture = await layOutLanding({ path: folder.path, branch: 'feature', variables: { FAKE_GIT_NO_PUSH: '1', }, },);
        const calls: string[] = [];
        const result = await runLanding({ fixture, quickChecks: greenChecks({ calls, },), deadlineSeconds: 0, },);
        expect(result.status,).not.toBe(0,);
        expectRefusal({ lines: result.lines, expected: ['origin/main did not hold',], },);
      },
    },),
    //endregion Refusals that need no check
  ],
},);
