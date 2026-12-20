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
  access,
  chmod,
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';
import { fileURLToPath, } from 'node:url';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  GitCommandFailedError,
  errorCodeOf,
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
 The file the stand-in's silent add writes when it reaches its own end after the launcher stopped waiting, which a control checks
 is there: the add was left running to its end rather than ended.
 */
const SILENT_ADD_ENDED_ON_ITS_OWN_MARKER = 'silent-add-ended-on-its-own.txt';

/**
 The file the stand-in's timer-only add writes at its own end, which a control checks so the stand-in ends after the control.
 */
const TIMER_ONLY_ENDED_ON_ITS_OWN_MARKER = 'timer-only-ended-on-its-own.txt';

/**
 The opening of the text the stand-in prints of the window it ended the add under, whose figure a control reads to show the bound
 held.
 */
const QUIET_ENDING_OPENING = 'showed no sign of work for ';

/**
 The closing of that text, after the whole number of seconds.
 */
const QUIET_ENDING_CLOSING = ' seconds';

/**
 The answer of a line that names no whole number of seconds.
 */
const NO_QUIET_SECONDS: unique symbol = Symbol('the launcher line names no whole number of seconds',);

/**
 Reads the whole number of seconds the quiet-ending line reports, without a pattern over text a host wrote.

 @param line - the line the launcher printed of the add's ending

 @returns the seconds the line names, or [[NO_QUIET_SECONDS]] when the line names none
 */
function quietSecondsIn({ line, }: { readonly line: string },): number | typeof NO_QUIET_SECONDS {
  if (!line.includes(QUIET_ENDING_OPENING,)) {
    return NO_QUIET_SECONDS;
  }
  const digitsStart = line.indexOf(QUIET_ENDING_OPENING,) + QUIET_ENDING_OPENING.length;
  if (!line.includes(QUIET_ENDING_CLOSING, digitsStart,)) {
    return NO_QUIET_SECONDS;
  }
  const closing = line.indexOf(QUIET_ENDING_CLOSING, digitsStart,);
  const digits = line.slice(digitsStart, closing,);
  if (digits.length === 0) {
    return NO_QUIET_SECONDS;
  }
  // The digits of a count printed by the launcher are ASCII, so a walk over their code units cannot split a character.
  for (const character of digits) {
    if ((character < '0') || (character > '9')) {
      return NO_QUIET_SECONDS;
    }
  }
  const seconds = Number(digits,);
  return Number.isFinite(seconds,) ? seconds : NO_QUIET_SECONDS;
}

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
   The stand-in program itself: `worktree add` hands the scenario to this package's stand-in program, and every other question is
   answered as a repository with no branch of that name and nothing to clear would answer it.
   */
  const program = `#!/bin/sh
# A stand-in for git, written by a control: it says nothing about what a real git does. \`worktree add\` hands the scenario to this
# package's stand-in program with \`exec\`, so the program that prints the add's lines is the very process the launcher starts and
# ends, and no process of a control's outlives the add it plays.
if [ "$1" = "worktree" ] && [ "$2" = "add" ]; then
  exec node "$PI_RUNS_ADD_STAND_IN_PROGRAM" "$PI_RUNS_ADD_STAND_IN_SCENARIO" "$PI_RUNS_ADD_STAND_IN_FOLDER"
fi
if [ "$1" = "rev-parse" ]; then
  exit 1
fi
exit 0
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
 Says whether a path is there, so a marker a killed add never wrote is told from a read that failed for another reason.

 @param path - the path to look for

 @returns whether it is there

 @example
 ```ts
 const there = await isThere('/runs/a-1/summary.json');
 ```
 */
async function isThere(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error) {
    if ((Error.isError(error,)) && (errorCodeOf(error,) === 'ENOENT')) {
      return false;
    }
    throw error;
  }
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
          name: 'stops waiting for an add that prints nothing at the window and leaves it running to its end, saying which window it was and where that window comes from',
          timeout: CONTROL_TIMEOUT_MILLISECONDS,
          fn: async () => {
            await using folder = await makeFolder();
            /**
             What the launcher did with an add that says nothing at all.
             */
            const { outcome, worktree, } = await anAdd({
              folder: folder.path,
              scenario: 'silent',
            },);
            // The add reaches its own end only by writing this marker, so its presence says the launcher stopped waiting without
            // ending the add.
            /**
             The file the add writes at its own end.
             */
            const marker = join(worktree, SILENT_ADD_ENDED_ON_ITS_OWN_MARKER,);
            /**
             When this control stops waiting for the add's own marker.
             */
            const deadline = Date.now() + 20_000;
            /* oxlint-disable eslint/no-await-in-loop -- the add ends on its own schedule after the launcher stopped waiting. See doc/lint/sequential-awaits.md. */
            while (!await isThere(marker,)) {
              if (Date.now() >= deadline) {
                break;
              }
              await wait(200,);
            }
            /* oxlint-enable eslint/no-await-in-loop */
            const endedOnItsOwn = await isThere(marker,);
            expect(endedOnItsOwn,).toBe(true,);
            // The line says what happened, that the add was left running, the window that held and where that window comes from.
            expect(outcome.failed,).toContain('left the add running',);
            expect(outcome.failed,).toContain('showed no sign of work for',);
            expect(outcome.failed,).toContain('is the window the Git policy wrapper gives a bulk step',);
            expect(outcome.failed,).toContain('CLI_GIT_CHILD_WAIT_SECONDS',);
            // The silence the line reports is at least the window the control gave its add, so the launcher stopped waiting after
            // that window and not before it.
            const quietSeconds = quietSecondsIn({ line: outcome.failed ?? '', });
            expect(quietSeconds,).not.toBe(NO_QUIET_SECONDS);
            expect(Number(quietSeconds,),).toBeGreaterThanOrEqual(CONTROL_WINDOWS.bulkMilliseconds / 1_000,);
          },
        },),
        it({
          name: 'stops waiting for an add whose notice only counts while nothing moves and leaves it running, because a clock is no sign of work',
          timeout: CONTROL_TIMEOUT_MILLISECONDS,
          fn: async () => {
            await using folder = await makeFolder();
            /**
             What the launcher did with an add that prints one step and a rising figure.
             */
            const { outcome, worktree, } = await anAdd({
              folder: folder.path,
              scenario: 'timer-only',
            },);
            expect(outcome.failed,).toContain('left the add running',);
            expect(outcome.failed,).toContain('showed no sign of work for',);
            expect(outcome.failed,).toContain('while it is copying the ignored files into the new worktree',);
            /**
             The file the stand-in writes at its own end.
             */
            const marker = join(worktree, TIMER_ONLY_ENDED_ON_ITS_OWN_MARKER,);
            /**
             When this control stops waiting for the stand-in to end on its own.
             */
            const deadline = Date.now() + 10_000;
            /* oxlint-disable eslint/no-await-in-loop -- the stand-in ends on its own after the launcher stopped waiting. See doc/lint/sequential-awaits.md. */
            while (!await isThere(marker,)) {
              if (Date.now() >= deadline) {
                break;
              }
              await wait(200,);
            }
            /* oxlint-enable eslint/no-await-in-loop */
            expect(await isThere(marker,),).toBe(true,);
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
