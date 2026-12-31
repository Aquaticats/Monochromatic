/**
 The landing command against throwaway repositories with a local bare origin, a main checkout, worktrees of their own,
 their own HOME, and a stand-in for the quick checks handed in as a value.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { chmod, mkdir, mkdtempDisposable, readFile, writeFile, } from 'node:fs/promises';
import { dirname, join, } from 'node:path';
import { text, } from 'node:stream/consumers';

import {
  environmentACheckChildIsGiven,
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  runLandingCommand,
  type QuickChecksOutcome,
  type QuickChecksRunner,
} from '../dist/final/node/land-a-branch-testing.mjs';

/**
 How many hexadecimal characters a full commit hash has.
 */
const COMMIT_DIGITS = 40;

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
 The hook that stands for the repository's auto-push after a merge in the main checkout.

 @param standingGit - path of the standing Git program
 @param eventsFile - file the hook records its start and end in, when the test asks for it

 @returns the hook script
 */
function postMergeHook({ standingGit, eventsFile, }: { readonly standingGit: string; readonly eventsFile?: string; }): string {
  const branchCheck = `[ "$(${standingGit} symbolic-ref --short HEAD)" = main ] || exit 0\n`;
  const push = `${standingGit} push --quiet origin main\n`;
  if (eventsFile === undefined) return `#!/bin/sh\n${branchCheck}${push}`;
  return `#!/bin/sh\n${branchCheck}printf 'start\\n' >> ${eventsFile}\nsleep 0.4\nprintf 'end\\n' >> ${eventsFile}\n${push}`;
}

/**
 Lays out the repository.

 @param path - disposable folder holding it
 @param branch - branch name of the worktree
 @param eventsFile - file the post-merge hook records its start and end in, when set

 @returns the fixture
 */
async function layOutLanding({ path, branch, eventsFile, }: { readonly path: string; readonly branch: string; readonly eventsFile?: string; },): Promise<LandingFixture> {
  const home = join(path, 'home',);
  const runtime = join(path, 'runtime',);
  const temporary = join(path, 'tmp',);
  await Promise.all([mkdir(home, { recursive: true, },), mkdir(runtime, { recursive: true, },), mkdir(temporary, { recursive: true, },),],);
  const environment = {
    ...environmentACheckChildIsGiven({ folder: path, home, runtime, temporary, },),
    ...fixtureGitEnvironment({ runtimeDirectory: runtime, },),
    GIT_AUTHOR_NAME: 'Fixture',
    GIT_AUTHOR_EMAIL: 'fixture@example.invalid',
    GIT_COMMITTER_NAME: 'Fixture',
    GIT_COMMITTER_EMAIL: 'fixture@example.invalid',
  };
  const origin = join(path, 'origin.git',);
  await gitStep({ cwd: path, args: ['init', '--bare', '--quiet', '--initial-branch=main', origin,], environment, },);
  const main = join(path, 'main',);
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
  const hooksFolder = join(main, '.git', 'hooks',);
  await mkdir(hooksFolder, { recursive: true, },);
  const hookPath = join(hooksFolder, 'post-merge',);
  await writeFile(hookPath, postMergeHook({ standingGit: standingGitProgram, ...(eventsFile === undefined ? {} : { eventsFile, }), },),);
  await chmod(hookPath, 0o755,);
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
 The last line printed by a landing command.

 @param lines - the lines it printed

 @returns the last line, or an empty string
 */
function lastLineOf(lines: readonly string[],): string {
  return lines.at(-1,) ?? '';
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
      name: 'runs the checks again when main moved code between the checks and the merge',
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
      name: 'lets two landings run one after the other without overlapping their merges',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'land-a-branch-two-',),);
        const eventsFile = join(folder.path, 'merge-events.txt',);
        const fixture = await layOutLanding({ path: folder.path, branch: 'feature-a', eventsFile, },);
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
        const fixture = await layOutLanding({ path: folder.path, branch: 'feature', },);
        await writeFile(join(fixture.main, '.git', 'hooks', 'post-merge',), '#!/bin/sh\nexit 0\n',);
        const calls: string[] = [];
        const result = await runLanding({ fixture, quickChecks: greenChecks({ calls, },), deadlineSeconds: 0, },);
        expect(result.status,).not.toBe(0,);
        expectRefusal({ lines: result.lines, expected: ['origin/main did not hold',], },);
      },
    },),
    //endregion Refusals that need no check
  ],
},);
