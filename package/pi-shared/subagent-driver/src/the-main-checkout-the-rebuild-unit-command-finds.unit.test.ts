/**
 The checkout the two units name, when the command is given the way the package's README gives it: this checkout, its own Git
 wrapper, and `mise`, which starts a package task in the package's own folder.

 The command's `--check` step only reads: it asks the manager three questions and reads the files the units name, so a case can run it
 on this machine without installing, removing or starting anything. Each case names a home of its own under the test harness's scratch
 folder, so neither the account's units nor the account's own unit folder is read for what a case asserts.

 Why the default checkout is worth these cases at all: on 2026-11-30
 `mise run //package/pi-shared/subagent-driver:pi-plugins-rebuild-unit -- --check` ended with
 "`<package folder>` is not a Git checkout" (issue 6796), because the command took the folder `mise` started it in as the main
 checkout, and this repository's Git wrapper refuses every question asked below the root of the repository
 (`doc/troubleshooting/cli-git-require-root-refuses-a-tools-git-question.md`). With `--repository=<the main checkout>` the same task
 installed both units and its check passed, so only the default was wrong.

 The case that starts the command at the top of the checkout this file runs in is the shape of a run: a run works in a worktree of the
 main checkout, and its own copy of this package is what `mise` starts. The units may name neither, because a worktree is removed with
 the run that works in it (`src/the-pi-plugins-rebuild-unit.ts`, `requireMainCheckout`).

 @module
 */

import { execFile, } from 'node:child_process';
import { existsSync, } from 'node:fs';
import { mkdtemp, realpath, rm, } from 'node:fs/promises';
import { dirname, join, resolve, } from 'node:path';
import { promisify, } from 'node:util';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

//region The command this checkout ships

/**
 The folder this file lies in, which is the package's own `src` folder and holds the command's file.
 */
const SOURCE_FOLDER = import.meta.dirname;

/**
 The package's own folder, which holds the `mise.toml` whose task the README names.
 */
const PACKAGE_FOLDER = dirname(SOURCE_FOLDER,);

/**
 The command's own entry file, which is what the package's task runs with `node` and what a case started off `mise` runs directly.
 */
const COMMAND_PATH = join(SOURCE_FOLDER, 'install-the-pi-plugins-rebuild-unit.ts',);

/**
 The task's name, as the root `mise.toml` gives it: the README's own line, without the `mise run` before it.
 */
const TASK_PATH = '//package/pi-shared/subagent-driver:pi-plugins-rebuild-unit';

/**
 The marker that says a folder is the top of a checkout: a folder in the main checkout, a file in a linked worktree.
 */
const CHECKOUT_MARKER = '.git';

/**
 The prefix of one case's home, so a reader of the scratch root knows what made it.
 */
const HOME_FOLDER_PREFIX = 'pi-plugins-rebuild-unit-finds-the-main-checkout-';

/**
 The name of the file the path unit watches, inside the Git directory every worktree of the checkout shares: its presence is what a
 case would find missing long before a checkout question was refused, so a case asserts the two are told apart.
 */
const REFLOG_FILE_PARTS: readonly string[] = [
  'logs',
  'refs',
  'heads',
  'main',
];

/**
 How long one start of the command may take. Each of them asks a manager three questions and reads a handful of files, and the bound
 only keeps a start that hangs from holding the case.
 */
const START_MILLISECONDS = 180_000;

/**
 How long one Git question may take: the three questions a case asks are answered from this checkout's own Git directory.
 */
const GIT_MILLISECONDS = 60_000;

/**
 The name `mise` gives a task's own folder in the environment, which a `mise` started from inside a `mise` task must not inherit: the
 names point it at the task that started it instead of the fixture's own.
 */
const MISE_ENVIRONMENT_PREFIX = 'MISE_';

/**
 `execFile` with a promise result, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs a program without a shell and waits for it to end.
 */
const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

//endregion The command this checkout ships

//region Starting the command and reading what it said

/**
 What one start printed and how it ended.
 */
type Started = {
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
};

/**
 Starts a program and answers with what it printed, whatever status it ended with.

 @param program - the program to start

 @param args - its own words

 @param cwd - the folder it runs in

 @param withoutMiseNames - whether the names that say which `mise` task this process is in are kept from it

 @returns what it printed and the status it ended with

 @throws Error when the program could not be started at all, which names what to put on `PATH`

 @example
 ```ts
 const started = await startCommand({ program: 'node', args: [COMMAND_PATH, '--check'], cwd: PACKAGE_FOLDER });
 ```
 */
async function startCommand({
  program,
  args,
  cwd,
  withoutMiseNames = false,
}: {
  readonly program: string;
  readonly args: readonly string[];
  readonly cwd: string;
  readonly withoutMiseNames?: boolean;
},): Promise<Started> {
  /**
   The environment the program runs with: this process's own, without the names a task's own `mise` must not see.
   */
  const environment: Record<string, string> = {};
  for (const [name, value,] of Object.entries(process.env,)) {
    if (value === undefined) continue;
    if (withoutMiseNames && name.startsWith(MISE_ENVIRONMENT_PREFIX,)) continue;
    environment[name] = value;
  }
  try {
    const ended = await execFileAsync(
      program,
      [...args,],
      {
        cwd,
        env: environment,
        encoding: 'utf8',
        timeout: START_MILLISECONDS,
        killSignal: 'SIGKILL',
      },
    );
    return {
      status: 0,
      stdout: ended.stdout,
      stderr: ended.stderr,
    };
  }
  catch (caught) {
    /**
     What a program that ended with a status reported, read field by field because a failure carries the status it exited with.
     */
    const failure = caught as {
      readonly code?: unknown;
      readonly message?: unknown;
      readonly stdout?: unknown;
      readonly stderr?: unknown;
    };
    const status = ((typeof failure.code) === 'number') ? failure.code : (-1);
    // A program that was never found is the one failure the message explains, and it is worth saying so rather than reporting a
    // status with nothing behind it.
    if (status === (-1)) {
      throw new Error(
        `${program} could not be run: ${String(failure.message,)}`,
        { cause: caught, },
      );
    }
    return {
      status,
      stdout: ((typeof failure.stdout) === 'string') ? failure.stdout : '',
      stderr: ((typeof failure.stderr) === 'string') ? failure.stderr : '',
    };
  }
}

/**
 The lines the command itself reported, from one start's standard error: `mise` prints its own lines there too, each of them opening
 with a bracket or with its own name, as a warning about a setting does, and the command's own lines never do.

 @param started - what one start printed

 @returns the report's lines, without the empty ones

 @example
 ```ts
 const lines = reportLinesOf(started);
 ```
 */
function reportLinesOf(started: Started,): readonly string[] {
  return started.stderr.split('\n',)
    .map(function trimmed(line,) {
      return line.trim();
    },)
    .filter(function isTheCommandsOwn(line,) {
      return (line.length > 0) && (!line.startsWith('[',)) && (!line.startsWith('mise ',));
    },);
}

/**
 The code a start printed that says nothing refused a Git question, which is not the empty string: no refusal's code is empty, so the
 empty string would read as one.
 */
const NO_REFUSAL: unique symbol = Symbol('no Git question was refused',);

/**
 The finding that says Git was asked below the root of a checkout, in either the wrapper's own words or the sentence the command
 prints when a question comes back refused.

 @param text - what a start printed

 @returns the finding's code when the text holds one, or {@link NO_REFUSAL}

 @example
 ```ts
 const refused = refusalIn({ text: started.stderr });
 ```
 */
function refusalIn({ text, }: { readonly text: string },): string | typeof NO_REFUSAL {
  return [
    'require-root/not-at-root',
    'is not a Git checkout',
    'is a linked worktree',
    'CheckoutNotFoundError',
  ].find(function namedInTheText(code,) {
    return text.includes(code,);
  },) ?? NO_REFUSAL;
}

//endregion Starting the command and reading what it said

//region The checkout this file runs in

/**
 One start of a Git question in a folder.

 @param args - Git's own words, without the program's name

 @param cwd - the folder Git runs in

 @returns what Git printed on standard output, trimmed

 @throws Error when Git did not end with status 0, naming what it printed

 @example
 ```ts
 const answer = await gitIn({ args: ['rev-parse', 'HEAD'], cwd: checkoutTop });
 ```
 */
async function gitIn({
  args,
  cwd,
}: {
  readonly args: readonly string[];
  readonly cwd: string;
},): Promise<string> {
  /**
   What Git printed and how it ended.
   */
  const started = await startCommand({
    program: 'git',
    args: [
      '-C',
      cwd,
      ...args,
    ],
    cwd,
  },);
  if (started.status !== 0) {
    throw new Error(
      `git ${args.join(' ',)} ended with status ${String(started.status,)}: ${started.stderr}`,
    );
  }
  return started.stdout.trim();
}

/**
 Says whether a path is there, by the operating system's own answer about the name alone.

 @param path - the path to look for

 @returns whether the operating system finds it

 @example
 ```ts
 const there = isThere({ path: '/repo/.git', });
 ```
 */
function isThere({ path, }: { readonly path: string },): boolean {
  return existsSync(path,);
}

/**
 The top of the checkout the test's own package lies in, found by walking up to the nearest folder a checkout marks, which is what
 `src/checkout-of-a-command.ts` does for the command itself: this repository's wrapper refuses a Git question asked anywhere below it.

 @returns the folder holding the checkout's marker

 @throws Error when no folder from the package up to the filesystem root holds one

 @example
 ```ts
 const top = await checkoutTopAroundThePackage();
 ```
 */
async function checkoutTopAroundThePackage(): Promise<string> {
  /**
   Every folder from the package up to the filesystem root, which is one entry per segment of the package's path.
   */
  const above: string[] = [];
  for (let folder = PACKAGE_FOLDER; ; folder = dirname(folder,)) {
    above.push(folder,);
    // The walk ends at the filesystem root, which is its own parent.
    if (dirname(folder,) === folder) break;
  }
  /**
   Whether each of those folders holds a checkout's marker, asked side by side.
   */
  const marked = above.map(function holdsOne(folder,) {
    return isThere({ path: join(folder, CHECKOUT_MARKER,), },);
  },);
  /**
   The nearest folder that holds one, which is the first in the order the walk read them.
   */
  const found = above.find(function isMarked(_folder, index,) {
    return marked[index] === true;
  },);
  if (found === undefined) {
    throw new Error(`no folder from ${PACKAGE_FOLDER} up to the filesystem root holds a ${CHECKOUT_MARKER}`,);
  }
  return found;
}

/**
 The main checkout the checkout this file runs in belongs to, asked of Git at the top of that checkout, which is the one folder the
 wrapper answers in.

 @param checkoutTop - the top of the checkout this file runs in

 @returns the folder holding the Git directory every worktree of it shares

 @example
 ```ts
 const main = await mainCheckoutOf({ checkoutTop });
 ```
 */
async function mainCheckoutOf({ checkoutTop, }: { readonly checkoutTop: string },): Promise<string> {
  /**
   What Git answered about the Git directory every worktree of the checkout shares: `.git` in the main checkout, and an absolute path
   inside it when the question is asked at the top of a worktree.
   */
  const commonDirectory = await gitIn({
    args: [
      'rev-parse',
      '--git-common-dir',
    ],
    cwd: checkoutTop,
  },);
  return dirname(resolve(
    checkoutTop,
    commonDirectory,
  ),);
}

/**
 Says whether a folder is a linked worktree of the checkout it belongs to, which the units may not name.

 @param folder - the folder to ask about

 @returns whether it is a worktree rather than the checkout itself

 @example
 ```ts
 const worktree = await isAWorktree({ folder: checkoutTop });
 ```
 */
async function isAWorktree({ folder, }: { readonly folder: string },): Promise<boolean> {
  /**
   The Git directory of that folder itself.
   */
  const own = await gitIn({
    args: [
      'rev-parse',
      '--absolute-git-dir',
    ],
    cwd: folder,
  },);
  /**
   The Git directory every worktree of it shares.
   */
  const common = await gitIn({
    args: [
      'rev-parse',
      '--git-common-dir',
    ],
    cwd: folder,
  },);
  return (await realpath(own,)) !== (await realpath(resolve(
    folder,
    common,
  ),));
}

//endregion The checkout this file runs in

//region One case's home and the words it passes

/**
 A home of the case's own, removed when the case's scope ends.
 */
type AHomeOfTheCase = {
  /**
   The home folder, which holds no units at all.
   */
  readonly home: string;

  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes a home folder of the case's own under the test harness's scratch root.

 @returns the home and its remover

 @example
 ```ts
 await using aHome = await makeAHome();
 ```
 */
async function makeAHome(): Promise<AHomeOfTheCase> {
  const home = await mkdtemp(join(scratchRoot(), HOME_FOLDER_PREFIX,),);
  return {
    home,
    async [Symbol.asyncDispose]() {
      await rm(home, { recursive: true, force: true, },);
    },
  };
}

/**
 The words the README's own line passes to the task: the check, a home of the case's own, and no checkout.

 @param home - the home the units are looked for in

 @returns the words after the task's name

 @example
 ```ts
 const words = checkWordsIn({ home: '/tmp/home' });
 ```
 */
function checkWordsIn({ home, }: { readonly home: string },): readonly string[] {
  return [
    '--check',
    '--home',
    home,
  ];
}

/**
 What one case asserts of a start that reached the check: the home's units are the ones that do not stand, and nothing refused a Git
 question on the way there.

 @param started - what the start printed

 @param home - the home the start named

 @example
 ```ts
 expectAReachedCheck({ started, home: aHome.home });
 ```
 */
function expectAReachedCheck({
  started,
  home,
}: {
  readonly started: Started;
  readonly home: string;
},): void {
  // Nothing refused a Git question: not the wrapper (`require-root`), not the command's own reading of the checkout, and not its
  // refusal of a linked worktree.
  expect(refusalIn({ text: started.stderr, },),).toBe(NO_REFUSAL,);
  // One status, because a home of the case's own holds no unit file: the check names what is missing rather than standing.
  expect(started.status,).toBe(1,);
  /**
   The command's own lines.
   */
  const reported = reportLinesOf(started,);
  expect(reported.length,).toBeGreaterThan(0,);
  // The first line names the home's own unit, which is the file the check found missing: the command reached the check, and it read
  // the home it was given rather than the account's.
  expect(reported[0],).toContain(join(
    home,
    '.config',
    'systemd',
    'user',
  ),);
}

//endregion One case's home and the words it passes

await describe({
  name: 'the checkout the rebuild unit command finds for itself',
  children: [
    it({
      name: 'reaches the check through the task the README gives, started in the package folder, when it names no repository',
      fn: async () => {
        await using aHome = await makeAHome();
        /**
         What `mise run //package/pi-shared/subagent-driver:pi-plugins-rebuild-unit -- --check --home <a home of the case>`
         printed, started in the package's own folder, which is where `mise` runs a package task.
         */
        const started = await startCommand({
          program: 'mise',
          args: [
            'run',
            TASK_PATH,
            '--',
            ...checkWordsIn({ home: aHome.home, },),
          ],
          cwd: PACKAGE_FOLDER,
          withoutMiseNames: true,
        },);
        expectAReachedCheck({
          started,
          home: aHome.home,
        },);
      },
      timeout: START_MILLISECONDS,
    },),
    it({
      name: 'reaches the check when it is started at the top of the checkout this test runs in, which is a worktree of the main checkout',
      fn: async () => {
        await using aHome = await makeAHome();
        /**
         The top of the checkout this file runs in.
         */
        const checkoutTop = await checkoutTopAroundThePackage();
        /**
         What the command printed when `node` started its own file there, which is the shape of a start a person makes by hand in a
         run's worktree.
         */
        const started = await startCommand({
          program: process.execPath,
          args: [
            COMMAND_PATH,
            ...checkWordsIn({ home: aHome.home, },),
          ],
          cwd: checkoutTop,
        },);
        expectAReachedCheck({
          started,
          home: aHome.home,
        },);
      },
      timeout: START_MILLISECONDS,
    },),
    it({
      name: 'still refuses a linked worktree named with --repository, which the default never names',
      skip: (await isAWorktree({ folder: await checkoutTopAroundThePackage(), },))
        ? false
        : 'this checkout is not a worktree of another one, so there is no worktree to name',
      fn: async () => {
        await using aHome = await makeAHome();
        /**
         The top of the checkout this file runs in, which is a worktree.
         */
        const checkoutTop = await checkoutTopAroundThePackage();
        /**
         What the command printed when the worktree was named outright.
         */
        const started = await startCommand({
          program: process.execPath,
          args: [
            COMMAND_PATH,
            ...checkWordsIn({ home: aHome.home, },),
            '--repository',
            checkoutTop,
          ],
          cwd: checkoutTop,
        },);
        expect(started.status,).toBe(1,);
        expect(started.stderr,).toContain('is a linked worktree',);
        // The refusal comes before the check, so nothing of the home's unit files was named: the account's units were not read for a
        // worktree the units may not name.
        expect(started.stderr,).not.toContain(join(
          aHome.home,
          '.config',
          'systemd',
          'user',
        ),);
      },
      timeout: START_MILLISECONDS,
    },),
    it({
      name: 'names the main checkout of this checkout, which is the folder the units and the watched reflog are read from',
      fn: async () => {
        /**
         The top of the checkout this file runs in.
         */
        const checkoutTop = await checkoutTopAroundThePackage();
        /**
         The main checkout that checkout belongs to.
         */
        const mainCheckout = await mainCheckoutOf({ checkoutTop, },);
        // A run works in a worktree, whose own top is not the folder any unit may name, and the checkout it was made from holds the
        // reflog the path unit watches.
        expect(isThere({
          path: join(
            mainCheckout,
            CHECKOUT_MARKER,
            ...REFLOG_FILE_PARTS,
          ),
        },),).toBe(true,);
        expect(isThere({
          path: join(
            mainCheckout,
            'package',
            'pi-shared',
            'subagent-driver',
            'src',
            'refresh-the-built-files-while-main-moves.ts',
          ),
        },),).toBe(true,);
      },
    },),
  ],
},);
