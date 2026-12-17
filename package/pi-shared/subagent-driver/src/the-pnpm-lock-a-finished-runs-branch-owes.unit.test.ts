/**
 The step that tells a finished run's branch when its workspace manifests and `pnpm-lock.yaml` disagree: a package the branch
 adds without its lock importer, and a manifest whose dependency fields changed without its lock importer changing, are each named
 in one line and in the run's summary with the command that mends them.

 The fixture's git commands run the standing Git with the test harness's fixture environment, never this repository's wrapper, so no
 throwaway commit reaches this account's service manager (`@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts`).

 @module
 */

import { execFile, } from 'node:child_process';
import {
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { promisify, } from 'node:util';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import {
  PACKAGE_LOCK_FIELD,
  type CommandOutput,
  type GitRunner,
  finishTheRun,
  writeThePnpmLockCheckOfAFinishedRun,
} from '../dist/final/node/index.mjs';

/**
 `execFile` with a promise result, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs a program without a shell and waits for it to end.
 */
const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

/**
 The command the line names to mend a disagreement, which one control asserts the line carries.
 */
const MENDING_COMMAND = 'mise exec -- pnpm install --lockfile-only';

/**
 The lockfile of the control whose base holds the root project and one workspace package, with no dependencies.
 */
const BASE_LOCK = "lockfileVersion: '9.0'\n\nimporters:\n\n  .: {}\n\n  package/a/existing: {}\n";

/**
 A folder for one test, removed when the test ends.

 @returns the folder's path, and the disposer that removes it
 */
async function makeFolder(): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   The folder, under the scratch root the harness gives this suite.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pnpm-lock-check-',),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, {
        recursive: true,
        force: true,
      },);
    },
  };
}

/**
 Runs one fixture Git command, throwing when it fails.

 @param folder - the folder to run in

 @param words - the git words

 @returns what git printed
 */
async function fixtureGitMust({
  folder,
  words,
}: {
  readonly folder: string;
  readonly words: readonly string[];
},): Promise<string> {
  try {
    /**
     What the command printed.
     */
    const done = await execFileAsync(
      standingGitProgram,
      [...words,],
      {
        cwd: folder,
        env: fixtureGitEnvironment(),
        encoding: 'utf8',
        timeout: 60_000,
        killSignal: 'SIGKILL',
      },
    );
    return done.stdout;
  }
  catch (caught) {
    /**
     What git printed to its standard error, when the failure carries it.
     */
    const failure = caught as { readonly stderr?: unknown };
    throw new Error(`git ${words.join(' ',)} in ${folder} failed: ${(typeof failure.stderr) === 'string' ? failure.stderr : String(caught,)}`, { cause: caught, },);
  }
}

/**
 The git runner the module is handed in these tests: the standing Git, with the fixture environment, answering every failure as a
 command that ended.

 @param request - the git words and the folder

 @returns what git answered
 */
async function fixtureGit({
  words,
  folder,
}: {
  readonly words: readonly string[];
  readonly folder: string;
}): Promise<CommandOutput> {
  try {
    /**
     What the command printed.
     */
    const done = await execFileAsync(
      standingGitProgram,
      [...words,],
      {
        cwd: folder,
        env: fixtureGitEnvironment(),
        encoding: 'utf8',
        timeout: 60_000,
        killSignal: 'SIGKILL',
      },
    );
    return {
      status: 0,
      stdout: done.stdout,
      stderr: done.stderr,
    };
  }
  catch (caught) {
    /**
     The failure as the process runner answers one.
     */
    const failure = caught as {
      readonly code?: unknown;
      readonly stdout?: unknown;
      readonly stderr?: unknown;
      readonly message?: unknown;
    };
    return {
      status: (typeof failure.code) === 'number' ? failure.code : 1,
      stdout: (typeof failure.stdout) === 'string' ? failure.stdout : '',
      stderr: (typeof failure.stderr) === 'string' ? failure.stderr : '',
      ...((typeof failure.message) === 'string' ? { problem: failure.message, } : {}),
    };
  }
}

/**
 One fixture checkout whose `main` holds a workspace and whose `feat/run` branch holds the files named.

 @param request - the test's folder and the files the branch changes or adds

 @returns the checkout and the run folder of the fixture run
 */
async function makeBranchFixture({
  folder,
  branchFiles = {},
}: {
  readonly folder: string;
  readonly branchFiles?: Readonly<Record<string, string>>;
},): Promise<{
  readonly checkout: string;
  readonly runFolder: string;
}> {
  /**
   The checkout the fixture branch was made in.
   */
  const checkout = join(folder, 'checkout',);
  /**
   The run folder of the fixture run.
   */
  const runFolder = join(
    folder,
    'runs',
    'a-run-1',
  );
  await mkdir(checkout, { recursive: true, },);
  await mkdir(runFolder, { recursive: true, },);
  /**
   The files the base commit holds.
   */
  const baseFiles: Readonly<Record<string, string>> = {
    'pnpm-workspace.yaml': "packages:\n  - 'package/*/*'\n",
    'package.json': '{"name":"root","private":true}\n',
    'pnpm-lock.yaml': BASE_LOCK,
    'package/a/existing/package.json': '{"name":"existing","private":true}\n',
  };
  await Promise.all(Object.entries(baseFiles,).map(async function writeBase([path, content,],) {
    /**
     The file's whole path.
     */
    const whole = join(checkout, path,);
    await mkdir(
      join(whole, '..',),
      { recursive: true, },
    );
    await writeFile(whole, content,);
  },),);
  await fixtureGitMust({
    folder: checkout,
    words: ['init', '--quiet', '--initial-branch=main', '.',],
  },);
  await fixtureGitMust({
    folder: checkout,
    words: ['config', 'user.name', 'a test of the driver',],
  },);
  await fixtureGitMust({
    folder: checkout,
    words: ['config', 'user.email', 'a-test-of-the-driver@example.invalid',],
  },);
  await fixtureGitMust({
    folder: checkout,
    words: ['add', '--', ...Object.keys(baseFiles,),],
  },);
  await fixtureGitMust({
    folder: checkout,
    words: ['commit', '--quiet', '--message=main',],
  },);
  await fixtureGitMust({
    folder: checkout,
    words: ['switch', '--create', 'feat/run',],
  },);
  /**
   The paths of the files the branch changes or adds, in the order they were given.
   */
  const paths = Object.keys(branchFiles,);
  await Promise.all(Object.entries(branchFiles,).map(async function writeOne([path, content,],) {
    /**
     The file's whole path.
     */
    const whole = join(checkout, path,);
    await mkdir(
      join(whole, '..',),
      { recursive: true, },
    );
    await writeFile(whole, content,);
  },),);
  if (paths.length > 0) {
    await fixtureGitMust({
      folder: checkout,
      words: ['add', '--', ...paths,],
    },);
    await fixtureGitMust({
      folder: checkout,
      words: ['commit', '--quiet', '--message=the branch files', '--', ...paths,],
    },);
  }
  await writeFile(
    join(runFolder, 'summary.json',),
    '{\n  "endReason": "idle",\n  "turns": 1\n}\n',
  );
  return {
    checkout,
    runFolder,
  };
}

/**
 The answer and reported lines one run of the step gave on a fixture.

 @param request - the fixture, whether the run worked in the main checkout, and the git runner

 @returns what the step answered and what it reported
 */
async function runTheStep({
  fixture,
  readOnlyInMain = false,
  git = fixtureGit,
}: {
  readonly fixture: {
    readonly checkout: string;
    readonly runFolder: string;
  };
  readonly readOnlyInMain?: boolean;
  readonly git?: GitRunner;
}): Promise<{
  readonly line?: string;
  readonly reported: readonly string[];
}> {
  /**
   Every line the step reported.
   */
  const reported: string[] = [];
  /**
   What the step answered.
   */
  const answer = await writeThePnpmLockCheckOfAFinishedRun({
    runName: 'a-run',
    runFolder: fixture.runFolder,
    base: 'main',
    worktree: fixture.checkout,
    readOnlyInMain,
    git,
    report: function report(line,) {
      reported.push(line,);
    },
  },);
  return {
    ...((answer.line === undefined) ? {} : { line: answer.line, }),
    reported,
  };
}

/**
 Reads one run's summary as its fields.

 @param runFolder - the run folder

 @returns the summary as JSON data
 */
async function summaryIn(runFolder: string,): Promise<Readonly<Record<string, unknown>>> {
  /**
   The summary's text.
   */
  const text = await readFile(join(runFolder, 'summary.json',), 'utf8',);
  return JSON.parse(text,) as Readonly<Record<string, unknown>>;
}

await describe({
  name: writeThePnpmLockCheckOfAFinishedRun.name,
  children: [
    it({
      name: 'names a workspace package the branch adds with no lock importer, in its line and its summary, with the command that mends it',
      fn: async () => {
        await using folder = await makeFolder();
        const fixture = await makeBranchFixture({
          folder: folder.path,
          branchFiles: {
            'package/a/new/package.json': '{"name":"new","private":true}\n',
          },
        },);
        const stepped = await runTheStep({ fixture, },);
        expect(stepped.line,).toContain('package/a/new',);
        expect(stepped.line,).toContain(MENDING_COMMAND,);
        expect(stepped.reported,).toEqual([`a-run: ${stepped.line}`,],);
        expect((await summaryIn(fixture.runFolder,))[PACKAGE_LOCK_FIELD],).toBe(stepped.line,);
      },
    },),
    it({
      name: 'says nothing for a workspace package the branch adds with its lock importer, and leaves the summary as it was',
      fn: async () => {
        await using folder = await makeFolder();
        const fixture = await makeBranchFixture({
          folder: folder.path,
          branchFiles: {
            'package/a/new/package.json': '{"name":"new","private":true}\n',
            'pnpm-lock.yaml': `${BASE_LOCK}\n  package/a/new: {}\n`,
          },
        },);
        const stepped = await runTheStep({ fixture, },);
        expect(stepped,).toEqual({
          reported: [],
        },);
        expect((await summaryIn(fixture.runFolder,))[PACKAGE_LOCK_FIELD],).toBeUndefined();
      },
    },),
    it({
      name: 'names a manifest whose dependencies changed while its lock importer stayed as it was',
      fn: async () => {
        await using folder = await makeFolder();
        const fixture = await makeBranchFixture({
          folder: folder.path,
          branchFiles: {
            'package/a/existing/package.json': '{"name":"existing","private":true,"dependencies":{"left-pad":"1.3.0"}}\n',
          },
        },);
        const stepped = await runTheStep({ fixture, },);
        expect(stepped.line,).toContain('package/a/existing/package.json',);
        expect(stepped.line,).toContain(MENDING_COMMAND,);
      },
    },),
    it({
      name: 'says nothing when the manifest changed its dependencies and the lock importer changed with it',
      fn: async () => {
        await using folder = await makeFolder();
        const fixture = await makeBranchFixture({
          folder: folder.path,
          branchFiles: {
            'package/a/existing/package.json': '{"name":"existing","private":true,"dependencies":{"left-pad":"1.3.0"}}\n',
            'pnpm-lock.yaml': "lockfileVersion: '9.0'\n\nimporters:\n\n  .: {}\n\n  package/a/existing:\n    dependencies:\n      left-pad:\n        specifier: 1.3.0\n        version: 1.3.0\n",
          },
        },);
        const stepped = await runTheStep({ fixture, },);
        expect(stepped,).toEqual({
          reported: [],
        },);
      },
    },),
    it({
      name: 'does not count a package under package/test-fixture outside the workspace patterns',
      fn: async () => {
        await using folder = await makeFolder();
        const fixture = await makeBranchFixture({
          folder: folder.path,
          branchFiles: {
            'package/test-fixture/oxlint-test-import/case/standard/package.json': '{"name":"outside","private":true}\n',
          },
        },);
        const stepped = await runTheStep({ fixture, },);
        expect(stepped,).toEqual({
          reported: [],
        },);
      },
    },),
    it({
      name: 'names the root manifest when its dependencies changed without its own lock importer changing',
      fn: async () => {
        await using folder = await makeFolder();
        const fixture = await makeBranchFixture({
          folder: folder.path,
          branchFiles: {
            'package.json': '{"name":"root","private":true,"devDependencies":{"left-pad":"1.3.0"}}\n',
          },
        },);
        const stepped = await runTheStep({ fixture, },);
        expect(stepped.line,).toContain('package.json',);
        expect(stepped.line,).toContain(MENDING_COMMAND,);
      },
    },),
    it({
      name: 'says nothing for a branch that changed no manifest and left no workspace to check, and writes nothing into the summary',
      fn: async () => {
        await using folder = await makeFolder();
        const fixture = await makeBranchFixture({
          folder: folder.path,
          branchFiles: {
            'doc/readme.md': 'the branch changed no manifest\n',
          },
        },);
        const stepped = await runTheStep({ fixture, },);
        expect(stepped,).toEqual({
          reported: [],
        },);
        expect((await summaryIn(fixture.runFolder,))[PACKAGE_LOCK_FIELD],).toBeUndefined();
      },
    },),
    it({
      name: 'says nothing for a run that worked in the main checkout itself',
      fn: async () => {
        await using folder = await makeFolder();
        const fixture = await makeBranchFixture({
          folder: folder.path,
          branchFiles: {
            'package/a/new/package.json': '{"name":"new","private":true}\n',
          },
        },);
        const stepped = await runTheStep({
          fixture,
          readOnlyInMain: true,
        },);
        expect(stepped,).toEqual({
          reported: [],
        },);
        expect((await summaryIn(fixture.runFolder,))[PACKAGE_LOCK_FIELD],).toBeUndefined();
      },
    },),
    it({
      name: 'names a manifest that is not JSON as the one that could not be checked',
      fn: async () => {
        await using folder = await makeFolder();
        const fixture = await makeBranchFixture({
          folder: folder.path,
          branchFiles: {
            'package/a/existing/package.json': 'not json\n',
          },
        },);
        const stepped = await runTheStep({ fixture, },);
        expect(stepped.line,).toContain('package/a/existing/package.json',);
        expect(stepped.line,).toContain('not JSON',);
      },
    },),
    it({
      name: 'names the git question that failed rather than leaving the branch unmentioned as a pass',
      fn: async () => {
        await using folder = await makeFolder();
        const fixture = await makeBranchFixture({
          folder: folder.path,
          branchFiles: {
            'package/a/new/package.json': '{"name":"new","private":true}\n',
          },
        },);
        const stepped = await runTheStep({
          fixture,
          git: async function failingGit() {
            return { status: 128, stdout: '', stderr: 'fatal: no such commit', };
          },
        },);
        expect(stepped.line,).toContain('not checked',);
        expect(stepped.line,).toContain('git merge-base',);
      },
    },),
    it({
      name: 'adds the line to the summary of a run whose unit ended, through the step that finishes the run',
      fn: async () => {
        await using folder = await makeFolder();
        const fixture = await makeBranchFixture({
          folder: folder.path,
          branchFiles: {
            'package/a/new/package.json': '{"name":"new","private":true}\n',
          },
        },);
        await writeFile(
          join(fixture.runFolder, 'summary.json',),
          '{\n  "endReason": "model-error",\n  "turns": 1\n}\n',
        );
        const processFolder = join(folder.path, 'processes',);
        await mkdir(processFolder, { recursive: true, },);
        const reported: string[] = [];
        await finishTheRun({
          runName: 'a-run',
          runFolder: fixture.runFolder,
          runsFolder: join(folder.path, 'runs',),
          unitStatus: 0,
          unitEnded: true,
          agentScratchFolder: join(folder.path, 'scratch',),
          wallSeconds: 60,
          readOnlyInMain: false,
          worktree: fixture.checkout,
          checkoutFolder: fixture.checkout,
          base: 'main',
          processFolder,
          commandLine: [],
          launcherEntry: '',
          wakesSoFar: 0,
          environment: process.env,
          git: fixtureGit,
          run: async function answeringRun(request,) {
            return {
              status: 0,
              stdout: request.words.includes('symbolic-ref',) ? 'refs/heads/feat/run\n' : '',
              stderr: '',
            };
          },
          report: function report(line,) {
            reported.push(line,);
          },
          wait: function waitNothing() {
            return Promise.resolve();
          },
          now: Date.now,
        },);
        const summary = await summaryIn(fixture.runFolder,);
        expect(summary[PACKAGE_LOCK_FIELD],).toContain('package/a/new',);
        expect(reported.some(function namesPackage(line,) {
          return line.includes('package/a/new',);
        },),).toBe(true,);
      },
    },),
    it({
      name: 'names the summary line that could not be written while still reporting the line',
      fn: async () => {
        await using folder = await makeFolder();
        const fixture = await makeBranchFixture({
          folder: folder.path,
          branchFiles: {
            'package/a/new/package.json': '{"name":"new","private":true}\n',
          },
        },);
        await rm(join(fixture.runFolder, 'summary.json',),);
        await mkdir(join(fixture.runFolder, 'summary.json',),);
        const stepped = await runTheStep({ fixture, },);
        expect(stepped.line,).toContain('package/a/new',);
        expect(stepped.reported.some(function namesSummary(line,) {
          return line.includes('the line for the summary could not be written');
        },),).toBe(true,);
      },
    },),
  ],
},);
