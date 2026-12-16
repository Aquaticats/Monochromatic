/**
 A run's unit, built by the function the launcher builds it with, asked of this machine's manager: does `gh` on the unit's `PATH`
 answer as the logged-in account inside the unit's private mount namespace, and does the checkout stay read-only?

 Why this test exists: issue 6998. A unit with `ReadOnlyPaths=` runs in a private user and mount namespace, and AppArmor's `gh`
 profile cannot write the session bus socket from there, so `gh` lost its keyring login and answered HTTP 401. The launcher now
 puts its own `gh` wrapper first on the unit's `PATH`; this test holds the login and the read-only checkout together.

 A machine with no user manager to answer is skipped with the reason it gave, so this test says something there rather than failing.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  mkdir,
  mkdtemp,
  readFile,
  realpath,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { promisify, } from 'node:util';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  fileSystemOfARun,
  gitRunnerOf,
  makeTheFoldersAToolMakesIn,
  pathOfARunThatCanStartContainers,
  runCommandWithChildProcess,
  unitCommandOf,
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
 How this test asks git a question, which is how the package asks it.
 */
const git = gitRunnerOf({ run: runCommandWithChildProcess, },);

/**
 Variables that turn every prompt git could ask into a failure.
 */
const GIT_ENVIRONMENT: Readonly<Record<string, string>> = {
  GIT_ASKPASS: '',
  GIT_TERMINAL_PROMPT: '0',
};

/**
 How long one question to the manager may take, in seconds.
 */
const MANAGER_PATIENCE_SECONDS = 60;

/**
 How long the unit may take to answer, in milliseconds.
 */
const UNIT_ANSWER_MILLISECONDS = 120_000;

/**
 A folder a test may write in, removed when the test ends.
 */
type AThrowawayFolder = {
  /**
   The folder's path.
   */
  readonly path: string;

  /**
   Removes the folder and everything under it.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 A folder a test may write in, removed when the test ends.

 @returns the folder, whose path is its real path

 @example
 ```ts
 await using folder = await makeFolder();
 ```
 */
async function makeFolder(): Promise<AThrowawayFolder> {
  /**
   The folder's path, with symbolic links resolved so that Git's answers and this package's compare equal.
   */
  const path = await realpath(
    await mkdtemp(join(scratchRoot(), 'pi-gh-login-in-the-run-',),),
  );
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, maxRetries: 5, retryDelay: 200, },);
    },
  };
}

/**
 Runs one git command in a folder.

 @param request - where git runs and its words

 @returns its standard output, trimmed

 @throws Error when git fails, which no fixture step may

 @example
 ```ts
 await gitIn({ folder: '/repo', words: ['init', '--initial-branch=main',], });
 ```
 */
async function gitIn({
  folder,
  words,
}: {
  readonly folder: string;
  readonly words: readonly string[];
},): Promise<string> {
  /**
   What git answered.
   */
  const answered = await execFileAsync('git', [...words,], {
    cwd: folder,
    env: {
      ...process.env,
      ...GIT_ENVIRONMENT,
    },
    encoding: 'utf8',
    timeout: 60_000,
    killSignal: 'SIGKILL',
  },);
  return answered.stdout.trim();
}

/**
 Asks this machine's manager whether it answers at all.

 @returns what it said when it does not answer, or nothing when it does

 @example
 ```ts
 const { reason, } = await noManagerReason();
 ```
 */
async function noManagerReason(): Promise<{ readonly reason?: string }> {
  try {
    await execFileAsync('systemd-run', [
      '--user',
      '--wait',
      '--collect',
      '--quiet',
      `--unit=probe-gh-login-manager-${String(process.pid,)}`,
      '--property=RuntimeMaxSec=30',
      '--property=CPUQuota=100%',
      '--property=MemoryMax=256M',
      '--property=TasksMax=64',
      '/bin/true',
    ], {
      encoding: 'utf8',
      timeout: MANAGER_PATIENCE_SECONDS * 1_000,
      killSignal: 'SIGKILL',
    },);
    return {};
  }
  catch (error) {
    return { reason: `no user manager answered ${String(error,)}`, };
  }
}

/**
 What the probe in the unit wrote into the run's folder.
 */
type GhProbeReport = {
  /**
   What `gh api user --jq .type` answered.
   */
  readonly ghLogin: { readonly status: number; readonly output: string };

  /**
   What a direct write into the checkout answered.
   */
  readonly checkoutWrite: { readonly status: number; readonly output: string };
};

/**
 One status a failed command reported.

 @param failure - what the command threw

 @returns that status, or one when it carried none

 @example
 ```ts
 const status = statusOf({ failure: error, });
 ```
 */
function statusOf({ failure }: { readonly failure: unknown },): number {
  /**
   What the failure carried where a status would be, which is only a number when the command ended with one.
   */
  const code: unknown = (((typeof failure) === 'object') && (failure !== null)) ? Reflect.get(failure, 'code',) : undefined;
  return ((typeof code) === 'number') ? code : (-1);
}

/**
 One text a failed command reported.

 @param failure - what the command threw

 @param name - the field's name

 @returns that text, or nothing when it was not one

 @example
 ```ts
 const printed = textOf({ failure: error, name: 'stderr', });
 ```
 */
function textOf({
  failure,
  name,
}: {
  readonly failure: unknown;
  readonly name: string;
},): string {
  /**
   What the failure carried under that name, which is only a text when it reported one.
   */
  const value: unknown = (((typeof failure) === 'object') && (failure !== null)) ? Reflect.get(failure, name,) : undefined;
  return ((typeof value) === 'string') ? value : '';
}

/**
 A command that either answered or ended with a status, read as one value.

 @param call - the call, which either answers with its printed output or throws

 @returns the status it ended with, and what it printed either way

 @example
 ```ts
 const ended = await endedOrFailed({ call: async () => await execFileAsync('systemd-run', [...], {}), });
 ```
 */
async function endedOrFailed({ call }: { readonly call: () => Promise<{ readonly stdout: string; readonly stderr: string }> }): Promise<{
  readonly status: number;
  readonly output: string;
}> {
  try {
    /**
     What the call answered.
     */
    const answered = await call();
    return { status: 0, output: `${answered.stdout}${answered.stderr}`, };
  }
  catch (error) {
    return {
      status: statusOf({ failure: error, },),
      output: `${textOf({ failure: error, name: 'stdout', },)}${textOf({ failure: error, name: 'stderr', },)}${textOf({ failure: error, name: 'message', },)}`,
    };
  }
}

/**
 Why every test here is skipped when this machine's manager does not answer, asked once for the whole file.
 */
const { reason: NO_MANAGER_REASON, } = await noManagerReason();

await describe({
  name: '',
  children: [
    describe({
      name: unitCommandOf.name,
      children: [
        it({
          name: 'gives a run\'s gh its login while the checkout stays read-only in the unit the launcher builds',
          fn: async () => {
            if (NO_MANAGER_REASON !== undefined) {
              console.log(`[${unitCommandOf.name}] a run's gh in its unit: skipped: ${NO_MANAGER_REASON}`,);
              return;
            }
            await using folder = await makeFolder();
            /**
             The checkout the run must not change, with one commit and the folder a tool makes in it.
             */
            const checkout = join(folder.path, 'checkout',);
            await mkdir(checkout, { recursive: true, },);
            await gitIn({ folder: checkout, words: ['init', '--initial-branch=main',], });
            await gitIn({
              folder: checkout,
              words: ['-c', 'user.name=Disposable', '-c', 'user.email=disposable@example.invalid', 'commit', '--allow-empty', '--message', 'base',],
            },);
            await writeFile(join(checkout, 'user-data.txt',), 'original user data\n',);
            /**
             The run's own folder.
             */
            const runFolder = join(folder.path, 'runs', 'a-1',);
            await mkdir(runFolder, { recursive: true, },);
            await makeTheFoldersAToolMakesIn({ checkoutFolder: checkout, },);
            /**
             What the run's unit may and may not write.
             */
            const fileSystem = await fileSystemOfARun({
              git,
              checkoutFolder: checkout,
              worktree: checkout,
              runFolder,
              worksInTheCheckoutItself: true,
            },);
            /**
             The `PATH` the unit gets, whose first folder holds the run's own `podman` and `gh`: node's folder is there so the
             wrapper's shebang finds node, as a session's `PATH` names it.
             */
            const pathOfTheUnit = await pathOfARunThatCanStartContainers({
              runFolder,
              packageFolder: import.meta.dirname,
              path: `${dirname(process.execPath,)}:/usr/local/bin:/usr/bin:/bin`,
            },);
            /**
             The words the launcher builds the run's unit with, and the probe this test runs in place of the driver.
             */
            const unit = unitCommandOf({
              runName: 'probe-gh-login-in-the-run-unit',
              cpuPercent: 200,
              memory: '2G',
              taskCount: 256,
              wallSeconds: 60,
              pathOfMiseEnvironment: pathOfTheUnit,
              home: process.env.HOME ?? '',
              node: process.execPath,
              driverEntry: join(import.meta.dirname, 'gh-probe-inside-the-run-unit.ts',),
              runFolder,
              workingFolder: checkout,
              promptFile: join(folder.path, 'prompt.md',),
              scratchFolder: join(folder.path, 'scratch',),
              provider: 'disposable',
              model: 'disposable',
              idleSeconds: 10,
              turnCap: 1,
              fileSystem,
              ...((process.env.XDG_RUNTIME_DIR === undefined) ? {} : { runtimeDirectory: process.env.XDG_RUNTIME_DIR, }),
            },);
            /**
             The launcher's own words with this test's unit name: everything else is what the launcher hands the manager, and the
             name is this test's so that no unit of a run's own name is started here.
             */
            const wordsThisTestOwns = unit.words.map(function namedForThisTest(word,) {
              return word.startsWith('--unit=',) ? `--unit=probe-gh-login-in-the-run-unit-${String(process.pid,)}` : word;
            },);
            /**
             What the unit itself answered.
             */
            const ended = await endedOrFailed({
              call: async function runTheUnit() {
                return await execFileAsync(unit.command, [
                  ...wordsThisTestOwns,
                  `--checkout=${checkout}`,
                ], {
                  encoding: 'utf8',
                  timeout: UNIT_ANSWER_MILLISECONDS,
                  killSignal: 'SIGKILL',
                },);
              },
            },);
            // What it printed is kept for the failure that names it.
            expect({ status: ended.status, printed: ended.output.slice(0, 300), },).toEqual({ status: 0, printed: ended.output.slice(0, 300), },);
            expect(ended.status,).toBe(0,);
            /**
             What the probe wrote, which says what each attempt answered.
             */
            const report = JSON.parse(await readFile(join(runFolder, 'gh-probe-report.json',), 'utf8',),) as GhProbeReport;
            expect({ status: report.ghLogin.status, output: report.ghLogin.output.slice(0, 300), },).toEqual({
              status: 0,
              output: 'User\n',
            },);
            // The checkout is read-only in this unit: the direct write ends with the operating system's own refusal.
            expect(report.checkoutWrite.status,).not.toBe(0,);
            expect(report.checkoutWrite.output,).toContain('EROFS',);
            // The checkout's own file is untouched.
            expect(await readFile(join(checkout, 'user-data.txt',), 'utf8',),).toBe('original user data\n',);
          },
        },),
      ],
    },),
  ],
},);
