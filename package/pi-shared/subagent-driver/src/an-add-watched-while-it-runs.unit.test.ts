/**
 The bound a launcher puts on a worktree add: how long an add may show no sign of work before it is ended, and what it is ended
 by.

 The owner's answer of 2026-11-29
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
 "How a slow `git worktree add` is judged: a bound on silence") makes the add's bound progress and no longer a clock, so these
 controls drive the launcher's own path (`makeWorktree` over the `git` this package builds) against a stand-in program that takes
 git's place, and check what a start does with an add that works, one that is silent, one that only counts, one that falls silent
 and works again, and one that moves files while printing nothing but the clock's notice.

 No control waits the shipped window: the windows reach the launcher as the wrapper's variable reaches it, which is the seam the
 wrapper itself offers, so each control names one second and reads the same rule at a scale a suite can afford.

 @module
 */

import {
  chmod,
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  GitCommandFailedError,
  makeWorktree,
  quietWindowsOf,
  type GitRunner,
  type QuietWindows,
  gitRunnerOf,
  runCommandWithChildProcess,
} from '../dist/final/node/index.mjs';

//region Constants

/**
 How long a control says an add may show no sign of work, in milliseconds, which is the whole seconds the wrapper's variable accepts.

 Four seconds is longer than a loaded machine takes to start the two node processes a stand-in add runs as, which is the one silence
 a control cannot make shorter: the stand-in's own lines come every tenth of a second, so a pause between them is never a window's
 worth.
 */
const CONTROL_WINDOWS: QuietWindows = quietWindowsOf({ environment: { CLI_GIT_CHILD_WAIT_SECONDS: '4', }, },);

/**
 The longest a control waits for a whole start, in milliseconds: two attempts of an add whose bound is a second each, the clearing
 between them, and what the machine itself costs. It is a bound a slow host is still inside, never the figure under test.
 */
const CONTROL_TIMEOUT_MILLISECONDS = 60_000;

/**
 The longest the stand-in's silent add lasts on its own, in milliseconds, which the launcher's own bound ends it well inside: a
 control asserts the bound ended it before the add could have ended itself.
 */
const STAND_IN_SILENT_LIFETIME_MILLISECONDS = 10_000;

/**
 The program the stand-in `git` hands a scenario to, which is this package's own stand-in.
 */
const STAND_IN_PROGRAM = fileURLToPath(new URL('stand-in-git-add-plays-fixture.ts', import.meta.url,),);

/**
 The name of the shell a control does not need, kept out of the environment the stand-in runs in.
 */
const STAND_IN_SCENARIO_VARIABLE = 'PI_RUNS_ADD_STAND_IN_SCENARIO';

/**
 The variable that hands the stand-in `git` the folder of the worktree it would make.
 */
const STAND_IN_FOLDER_VARIABLE = 'PI_RUNS_ADD_STAND_IN_FOLDER';

/**
 The variable that hands the stand-in `git` the program that plays a scenario.
 */
const STAND_IN_PROGRAM_VARIABLE = 'PI_RUNS_ADD_STAND_IN_PROGRAM';

//endregion Constants

//region The stand-in git of a control

/**
 Writes the stand-in `git` a control puts first on the `PATH` its launcher searches.

 It is JavaScript and not TypeScript because a program's name is the whole of what a `PATH` search finds: the file is named `git`,
 so node reads it as a program without an extension and strips no types from it. Every line of it says it is a stand-in.

 @param folder - the folder to write the stand-in into

 @returns the folder to put first on the `PATH`

 @example
 ```ts
 const bin = await writeStandInGit({ folder });
 ```
 */
async function writeStandInGit({ folder, }: { readonly folder: string },): Promise<string> {
  /**
   The folder holding the stand-in program.
   */
  const bin = join(
    folder,
    'bin',
  );
  await mkdir(
    bin,
    { recursive: true, },
  );
  /**
   The stand-in program itself: `worktree add` plays the scenario the control named, and every other question is answered as a
   repository with no branch of that name and nothing to clear would answer it.
   */
  const program = `#!/usr/bin/env node
// A stand-in for git, written by a control: it says nothing about what a real git does. \`worktree add\` hands the scenario to this
// package's stand-in program, and every other question is one a repository with no run branch answers as this does.
import { spawnSync } from 'node:child_process';

const words = process.argv.slice(2);
if ((words[0] === 'worktree') && (words[1] === 'add')) {
  const played = spawnSync(process.execPath, [
    process.env.${STAND_IN_PROGRAM_VARIABLE},
    process.env.${STAND_IN_SCENARIO_VARIABLE},
    process.env.${STAND_IN_FOLDER_VARIABLE},
  ], { stdio: 'inherit' });
  process.exitCode = played.status ?? 1;
}
else {
  process.exitCode = (words[0] === 'rev-parse') ? 1 : 0;
}
`;
  /**
   The stand-in's own path, which is what a `PATH` search for `git` finds first.
   */
  const git = join(
    bin,
    'git',
  );
  await writeFile(
    git,
    program,
    'utf8',
  );
  // A program a `PATH` search finds is one the account may run.
  await chmod(
    git,
    0o700,
  );
  return bin;
}

/**
 A folder a control throws away.

 @returns the folder, and how to remove it

 @example
 ```ts
 await using folder = await makeFolder();
 ```
 */
async function makeFolder(): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-add-bound-',),);
  return {
    path,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        path,
        { recursive: true, force: true, },
      );
    },
  };
}

/**
 The `git` a control asks, which is the one this package builds, with the stand-in first on the `PATH` its add searches.

 @param bin - the folder holding the stand-in

 @param scenario - the scenario the stand-in's `git worktree add` plays

 @param worktree - the folder the add would make

 @returns how one git question is asked

 @example
 ```ts
 const git = standInGitOf({ bin, scenario: 'working', worktree });
 ```
 */
function standInGitOf({
  bin,
  scenario,
  worktree,
}: {
  readonly bin: string;
  readonly scenario: string;
  readonly worktree: string;
},): { readonly git: GitRunner; readonly readLines: string[] } {
  /**
   The lines the launcher read from the add while it ran, which is what its bound is judged on.
   */
  const readLines: string[] = [];
  /**
   The variables the stand-in reads, which this process's own environment carries to the child.
   */
  const named: Record<string, string> = {
    [STAND_IN_PROGRAM_VARIABLE]: STAND_IN_PROGRAM,
    [STAND_IN_SCENARIO_VARIABLE]: scenario,
    [STAND_IN_FOLDER_VARIABLE]: worktree,
    // The stand-in's folder first, so a search for `git` finds the stand-in, and the search this process already had after it, so
    // the stand-in's own `node` is found by the interpreter its first line names.
    PATH: `${bin}:${process.env.PATH ?? ''}`,
  };
  // The launcher hands no environment to a git question, so the stand-in reads these of the process that runs it: they are set
  // here, and a control runs one add at a time.
  for (const [name, value,] of Object.entries(named,)) {
    process.env[name] = value;
  }
  return {
    readLines,
    git: gitRunnerOf({
      run: runCommandWithChildProcess,
      onLine: function keepTheLine(line: string,): void {
        readLines.push(line,);
      },
    },),
  };
}

//endregion The stand-in git of a control

//region What a start sees

/**
 A worktree a control asks the launcher to make.

 @param folder - the folder the stand-in writes into

 @param scenario - what the stand-in's add plays

 @returns the worktree's path, and the launcher's answer

 @example
 ```ts
 const { worktree, added } = await anAdd({ folder, scenario: 'working' });
 ```
 */
async function anAdd({
  folder,
  scenario,
}: {
  readonly folder: string;
  readonly scenario: string;
},): Promise<{
  readonly worktree: string;

  /**
   What the launcher answered, or the failure it threw.
   */
  readonly outcome: { readonly note?: string; readonly failed?: string };

  /**
   The lines the launcher read from the add as it ran.
   */
  readonly readLines: readonly string[];
}> {
  /**
   The worktree the add would make.
   */
  const worktree = join(
    folder,
    '.claude',
    'worktrees',
    'pi-a',
  );
  await mkdir(
    worktree,
    { recursive: true, },
  );
  // A folder without `.git` is no worktree, and a launcher removes an empty one before it adds: the stand-in writes its own bytes
  // into the folder the add would fill, so nothing is left in it here.
  await rm(
    worktree,
    { recursive: true, force: true, },
  );
  /**
   The folder holding the stand-in program.
   */
  const bin = await writeStandInGit({ folder, },);
  /**
   How one git question is asked.
   */
  const { git, readLines, } = standInGitOf({
    bin,
    scenario,
    worktree,
  },);
  try {
    return {
      worktree,
      readLines,
      outcome: { note: await makeWorktree({
        git,
        checkoutFolder: folder,
        worktree,
        branch: 'feat/a',
        base: 'main',
        windows: CONTROL_WINDOWS,
      },), },
    };
  }
  catch (error) {
    return {
      worktree,
      readLines,
      outcome: { failed: String(error,), },
    };
  }
}

//endregion What a start sees

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: 'the bound a launcher puts on a worktree add',
      children: [
        it({
          name: 'lets an add that goes on showing work outlive every window it would have been ended at',
          timeout: CONTROL_TIMEOUT_MILLISECONDS,
          fn: async () => {
            await using folder = await makeFolder();
            /**
             When the launcher was asked for the worktree.
             */
            const askedAt = Date.now();
            /**
             What the launcher did with an add that enters one step after another.
             */
            const { outcome, readLines, } = await anAdd({
              folder: folder.path,
              scenario: 'working',
            },);
            expect(outcome.failed,).toBeUndefined();
            expect(outcome.note,).toContain('new branch feat/a at main',);
            // The launcher reads the lines the wrapper prints, which is what the owner's answer names as the sign it reads.
            expect(readLines.length,).toBeGreaterThan(1,);
            expect(readLines[0],).toContain('`git worktree add` is still running after',);
            // An add that works is waited for past more than one window rather than ended at it.
            expect(Date.now() - askedAt,).toBeGreaterThan(CONTROL_WINDOWS.bulkMilliseconds,);
          },
        },),
        it({
          name: 'ends an add that prints nothing only after the window, saying which window it was and where that window comes from',
          timeout: CONTROL_TIMEOUT_MILLISECONDS,
          fn: async () => {
            await using folder = await makeFolder();
            /**
             When the launcher was asked for the worktree.
             */
            const askedAt = Date.now();
            /**
             What the launcher did with an add that says nothing at all.
             */
            const { outcome, } = await anAdd({
              folder: folder.path,
              scenario: 'silent',
            },);
            // The line says what happened, the window that held and where that window comes from.
            expect(outcome.failed,).toContain('showed no sign of work for',);
            expect(outcome.failed,).toContain('is the window the Git policy wrapper gives a bulk step',);
            expect(outcome.failed,).toContain('CLI_GIT_CHILD_WAIT_SECONDS',);
            // It is ended at the window and not waited out: two attempts that ran the stand-in's own silent add to its end would
            // take twice that lifetime, and would answer no failure at all, because such an add exits zero.
            expect(Date.now() - askedAt,).toBeLessThan(STAND_IN_SILENT_LIFETIME_MILLISECONDS * 2,);
          },
        },),
        it({
          name: 'ends an add whose notice only counts while nothing moves, because a clock is no sign of work',
          timeout: CONTROL_TIMEOUT_MILLISECONDS,
          fn: async () => {
            await using folder = await makeFolder();
            /**
             What the launcher did with an add that prints one step and a rising figure.
             */
            const { outcome, } = await anAdd({
              folder: folder.path,
              scenario: 'timer-only',
            },);
            expect(outcome.failed,).toContain('showed no sign of work for',);
            expect(outcome.failed,).toContain('while it is copying the ignored files into the new worktree',);
          },
        },),
        it({
          name: 'lets an add live when it falls silent and works again inside the window',
          timeout: CONTROL_TIMEOUT_MILLISECONDS,
          fn: async () => {
            await using folder = await makeFolder();
            /**
             What the launcher did with an add that says nothing, then moves again.
             */
            const { outcome, } = await anAdd({
              folder: folder.path,
              scenario: 'silent-then-work',
            },);
            expect(outcome.failed,).toBeUndefined();
            expect(outcome.note,).toContain('new branch feat/a at main',);
          },
        },),
        it({
          name: 'lets an add live while it moves files on the disk, although its only lines are the clock notice',
          timeout: CONTROL_TIMEOUT_MILLISECONDS,
          fn: async () => {
            await using folder = await makeFolder();
            /**
             What the launcher did with an add in the step that copies files and prints only the notice.
             */
            const { outcome, } = await anAdd({
              folder: folder.path,
              scenario: 'copying',
            },);
            expect(outcome.failed,).toBeUndefined();
            expect(outcome.note,).toContain('new branch feat/a at main',);
          },
        },),
      ],
    },),
  ],
},);
