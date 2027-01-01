#!/usr/bin/env node
/**
 A stand-in for the Git policy wrapper's `git worktree add`, playing one scenario of an add that prints the lines the wrapper
 prints, so a control of the launcher's bound reads those lines and no real add.

 It is a stand-in and says so here: no claim about a real add rests on it. Each line it prints is one the wrapper builds, copied
 from a real capture of 2026-11-27 (`~/temp/agent/pi-runs/issue-6534-trash-removal-control-holds-threaded-start-failure.log`) and
 built by `notice_line_on_route` in `package/git-policy/cli/src/native/worktree/add_standing_notice.rs`.

 The scenarios:

 - `working`, an add that enters one step after another and ends: the sign of work is the step each notice names.
 - `silent`, an add that prints nothing at all.
 - `timer-only`, an add whose notice repeats about one step while nothing moves, which is what a wedged add prints.
 - `silent-then-work`, an add that says nothing, then works again: the silence is shorter than the window a control gives it.
 - `copying`, an add in the one step that prints nothing but the clock's notice while it moves files, which is what the copy of a
   checkout's ignored state does.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  argv,
  stderr,
} from 'node:process';
import { setTimeout as wait, } from 'node:timers/promises';

/**
 Milliseconds in one second, which the notice's figure is counted in.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Which of the words the fixture hands over names the scenario, after the program's own name and the one Node puts first.
 */
const THE_SCENARIO_ARGUMENT = 2;

/**
 Which of them names the folder the add would fill.
 */
const THE_FOLDER_ARGUMENT = 3;

/**
 The status this stand-in ends with when a fixture names a scenario it does not play.
 */
const EXIT_CODE_OF_A_STAND_IN_THAT_KNOWS_NO_SCENARIO = 2;

/**
 Milliseconds the stand-in waits between two of its lines, and between two of its file writes.

 It is well under the shortest window a control gives an add, so a machine that holds a line back for a moment is still no silence the
 launcher reads as the add's end.
 */
const STEP_MILLISECONDS = 100;

/**
 Milliseconds the silent window of the `silent-then-work` scenario lasts, which a control makes shorter than its own window.
 */
const SILENT_START_MILLISECONDS = 1_500;

/**
 The head of every line this stand-in prints, quoted from the wrapper's standing notice.
 */
const NOTICE_HEAD = 'monochromatic-git-policy-cli: `git worktree add` is still running after ';

/**
 The tail of every line this stand-in prints, quoted from the same notice.
 */
const NOTICE_TAIL = '. Nothing here waits for another command to finish, so a step that lasts is working rather than stuck, and a '
  + 'step that fails names what failed.';

/**
 The steps the `working` scenario enters, in the words the wrapper prints for them, quoted from the capture named above: the first
 two are its own sentences for a Git run, and the last is how it names the copy.
 */
const WORKING_STEPS: readonly string[] = [
  "it is in Git's own `git check-ignore`",
  "it is in Git's own `git ls-files`",
  'it is copying the ignored files into the new worktree',
];

/**
 The step the `copying` scenario stays in, quoted from the same capture.
 */
const COPYING_STEP = 'it is copying the ignored files into the new worktree';

/**
 Milliseconds the `silent` scenario waits, which is long enough that the launcher's own bound stops waiting first and short enough
 that a control leaves no process of its own behind for long.
 */
const SILENT_MILLISECONDS = 15_000;

/**
 Milliseconds the `timer-only` scenario keeps printing one rising clock notice, which is longer than the control's four-second
 window so the launcher stops waiting, and short enough that the stand-in ends on its own after the control does.
 */
const TIMER_ONLY_MILLISECONDS = 6_000;

/**
 The file the `timer-only` scenario writes at its own end, which a control checks so the stand-in ends after the control.
 */
const TIMER_ONLY_ENDED_ON_ITS_OWN_MARKER = 'timer-only-ended-on-its-own.txt';

/**
 The file the `silent` scenario writes only if it reaches its own end instead of being ended by the launcher's bound, which a control
 asserts is absent. Written inside the worktree folder it would have made, which a killed add never makes.
 */
const SILENT_ADD_ENDED_ON_ITS_OWN_MARKER = 'silent-add-ended-on-its-own.txt';

/**
 The bytes one block of the `copying` scenario's write holds, which is the block size `dd` writes a file in.
 */
const BYTES_PER_BLOCK = 65_536;

/**
 How many blocks one write of the `copying` scenario puts on the disk, which is one file of a checkout's ignored state: two blocks,
 synced, is a write the kernel takes to the disk rather than one it holds in a cache alone, and small enough that a control's copy
 costs the machine little.
 */
const COPIED_BLOCKS_PER_WRITE = 2;

/**
 How many steps a scenario names, which outlasts several windows of a control.
 */
const STEP_LINES = 50;

/**
 One scenario this stand-in plays.
 */
type Scenario = 'working' | 'silent' | 'timer-only' | 'silent-then-work' | 'copying';

/**
 Says whether a word names one of the scenarios.

 @param word - the word the fixture handed over

 @returns whether it is a scenario this stand-in plays

 @example
 ```ts
 const known = isAScenario('copying');
 ```
 */
function isAScenario(word: string,): word is Scenario {
  return (word === 'working')
    || (word === 'silent')
    || (word === 'timer-only')
    || (word === 'silent-then-work')
    || (word === 'copying');
}

/**
 Builds one line of the wrapper's standing notice.

 @param waited - how long the add has been running, which the line says in seconds

 @param step - the words of the step the add is in

 @returns the line, as the wrapper writes it

 @example
 ```ts
 const line = noticeLine({ waited: 5_000, step: COPYING_STEP });
 ```
 */
function noticeLine({
  waited,
  step,
}: {
  readonly waited: number;
  readonly step: string;
},): string {
  return `${NOTICE_HEAD}${String(Math.floor(waited / MILLISECONDS_PER_SECOND,),)} seconds; ${step}${NOTICE_TAIL}`;
}

/**
 Prints one line of the standard error, which is where the wrapper prints its own.

 @param line - the line to print

 @example
 ```ts
 say({ line: noticeLine({ waited: 0, step: COPYING_STEP }) });
 ```
 */
function say({ line, }: { readonly line: string },): void {
  stderr.write(`${line}\n`,);
}

/**
 Writes one file of a copy and syncs it, so its bytes reach the disk rather than a cache alone.

 It is a program's own call and not this one's: node refuses `sync` in a child whose permission model is on, and `dd` writes and
 syncs a file the way a copy of a worktree's ignored state does.

 @param path - the file that stands for one file of a checkout's ignored state

 @example
 ```ts
 await writeOnTheDisk({ path: join(folder, 'stand-in-copied-file') });
 ```
 */
async function writeOnTheDisk({ path, }: { readonly path: string },): Promise<void> {
  /**
   The `dd` that writes the file, and its arguments.
   */
  const writing = spawn(
    'dd',
    [
      'if=/dev/zero',
      `of=${path}`,
      `bs=${String(BYTES_PER_BLOCK,)}`,
      `count=${String(COPIED_BLOCKS_PER_WRITE,)}`,
      'conv=fsync',
      'status=none',
    ],
  );
  await once(
    writing,
    'close',
  );
}

/**
 Runs the scenario the fixture named, in the folder the fixture named.

 @example
 ```ts
 play();
 ```
 */
async function play(): Promise<void> {
  /**
   The scenario the fixture named.
   */
  const named = argv[THE_SCENARIO_ARGUMENT] ?? '';
  /**
   The worktree the add would make, which the copying scenario writes its bytes into.
   */
  const folder = argv[THE_FOLDER_ARGUMENT] ?? '';
  if (!isAScenario(named,)) {
    say({ line: `stand-in: ${named} is no scenario this stand-in plays`, });
    // A name no scenario answers is this stand-in's own fault, and a status is how a caller reads it.
    process.exitCode = EXIT_CODE_OF_A_STAND_IN_THAT_KNOWS_NO_SCENARIO;
    return;
  }
  /**
   When the add began, which every line counts from.
   */
  const beganAt = Date.now();
  if (named === 'silent') {
    // An add that prints nothing and ends on its own only if the launcher's bound fails to end it first: the marker this writes at
    // its own end is therefore absent whenever the bound did its work.
    await wait(SILENT_MILLISECONDS,);
    await mkdir(
      folder,
      { recursive: true, },
    );
    await writeFile(
      join(
        folder,
        SILENT_ADD_ENDED_ON_ITS_OWN_MARKER,
      ),
      'the silent add reached its own end\n',
    );
    return;
  }
  if (named === 'timer-only') {
    while ((Date.now() - beganAt) < TIMER_ONLY_MILLISECONDS) {
      /* oxlint-disable eslint/no-await-in-loop -- a notice repeats at a cadence, which is the whole of this scenario */
      // One step, one rising figure: what the clock prints while nothing moves. The first line comes at once, so the clock the
      // launcher starts at the process is never what this scenario measures.
      say({ line: noticeLine({
        waited: Date.now() - beganAt,
        step: COPYING_STEP,
      },), });
      await wait(STEP_MILLISECONDS,);
      /* oxlint-enable eslint/no-await-in-loop */
    }
    await mkdir(
      folder,
      { recursive: true, },
    );
    await writeFile(
      join(
        folder,
        TIMER_ONLY_ENDED_ON_ITS_OWN_MARKER,
      ),
      'the timer-only add reached its own end\n',
    );
    return;
  }
  if (named === 'silent-then-work') {
    // A line at once, so the silence this scenario plays is the add's and not the machine's start-up, then nothing for a while,
    // then the add moves again: a control makes its window longer than this silence.
    say({ line: noticeLine({
      waited: Date.now() - beganAt,
      step: WORKING_STEPS[0] ?? COPYING_STEP,
    },), });
    await wait(SILENT_START_MILLISECONDS,);
  }
  if (named === 'copying') {
    // An add makes the worktree it fills, so this stands the folder up as the one an add would leave behind.
    await mkdir(
      folder,
      { recursive: true, },
    );
    /**
     The file the copy writes, which is one file of a checkout's ignored state.
     */
    const copying = join(
      folder,
      'stand-in-copied-file',
    );
    for (let written = 0; written < STEP_LINES; written += 1) {
      /* oxlint-disable eslint/no-await-in-loop -- one copy after another is what this scenario plays; see
         doc/lint/sequential-awaits.md */
      // The bytes reach the disk and not a cache alone, because the launcher's bound counts the bytes a process moves there and a
      // notice written to a pipe is no such byte. `dd` writes them and syncs them, which is a program's own call and not this
      // script's: node refuses `fsync` in a child whose permission model is on.
      await writeOnTheDisk({ path: copying, },);
      await wait(STEP_MILLISECONDS,);
      /* oxlint-enable eslint/no-await-in-loop */
      say({ line: noticeLine({
        waited: Date.now() - beganAt,
        step: COPYING_STEP,
      },), });
    }
    return;
  }
  for (let line = 0; line < STEP_LINES; line += 1) {
    /* oxlint-disable eslint/no-await-in-loop -- one step follows another, which is what this scenario plays; see
       doc/lint/sequential-awaits.md */
    await wait(STEP_MILLISECONDS,);
    /* oxlint-enable eslint/no-await-in-loop */
    say({ line: noticeLine({
      waited: Date.now() - beganAt,
      step: WORKING_STEPS[line % WORKING_STEPS.length] ?? COPYING_STEP,
    },), });
  }
}

await play();
