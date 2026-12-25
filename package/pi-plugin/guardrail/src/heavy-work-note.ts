/**
 The note a shell call gets before heavy work starts on a loaded computer, for both hosts.

 It refuses nothing: the call runs as asked, and the note says what is how busy
 and where this very work can run instead.

 @module
 */

import { stat, } from 'node:fs/promises';
import { homedir, } from 'node:os';
import { setTimeout, } from 'node:timers/promises';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  LXO_THRESHOLD_PERCENT,
  type LocalResourceSources,
} from '@monochromatic-dev/mvm-cli/ts/backend/local-resources-types.ts';

import { aWorktreeAddRuns, } from './another-worktree-add.ts';
import {
  busyParts,
  loadSourcesOfThisComputer,
} from './computer-load.ts';
import { elsewhereOf, } from './heavy-work-elsewhere.ts';
import { readHeavyWork, } from './heavy-work-read.ts';
import type {
  HeavyWork,
  HeavyWorkFiles,
} from './heavy-work-types.ts';

//region Logger

/**
 Logger root of the note.
 */
const l = tagged({ tag: 'pi-guardrail-heavy-work', },);

//endregion Logger

//region Constants

/**
 Sentinel for a call that gets no note.
 */
const NO_NOTE: unique symbol = Symbol('this call gets no note before heavy work',);

/**
 Longest the note may take before the call goes on without it.

 A note must never hold a call back, and in Claude Code a hook that outlives its own bound refuses the call.
 Measured 2026-12-25 on a loaded Linux workstation (load average 54 to 72 on 30 threads):
 reading the computer took 254 to 269 ms, of which 250 ms is the probe's pause between its two readings,
 and looking for a running `git worktree add` took 13 to 26 ms.
 */
const NOTE_DEADLINE_MS = 5_000;

//endregion Constants

//region Sources

/**
 What making a note reads, injectable for tests.
 */
type NoteSources = {
  /**
   File system questions of the reader of commands.
   */
  readonly files: HeavyWorkFiles;
  /**
   Sources of the load readings.
   */
  readonly load: LocalResourceSources;
  /**
   Longest the note may take.
   */
  readonly deadlineMs: number;
};

/**
 Tells whether anything stands at a path.

 @param path - path

 @returns whether it can be reached

 @example
 ```ts
 await pathStands('/repo/.git');
 ```
 */
async function pathStands(path: string,): Promise<boolean> {
  try {
    // Most paths asked about do not exist, and answering that with no error made saves its cost on every search.
    return (await stat(
      path,
      { throwIfNoEntry: false, },
    )) !== undefined;
  }
  catch (error: unknown) {
    l.debug(`${path} cannot be asked about: ${caughtValueText(error,)}`,);
    return false;
  }
}

/**
 The sources of this computer.

 @returns sources that read this computer

 @example
 ```ts
 await noteBeforeHeavyWork({ command: 'cargo test', cwd: '/repo', sources: noteSourcesOfThisComputer() });
 ```
 */
function noteSourcesOfThisComputer(): NoteSources {
  return {
    deadlineMs: NOTE_DEADLINE_MS,
    files: {
      exists: pathStands,
      home: homedir(),
    },
    load: loadSourcesOfThisComputer(),
  };
}

//endregion Sources

//region Note

/**
 Writes the note of the heavy work a command starts, when the computer is loaded.

 @param work - heavy work the command's words start

 @param cwd - folder the call starts in

 @param sources - what to read

 @returns the note, one line, or {@link NO_NOTE}

 @example
 ```ts
 await writeNote({ work, cwd: '/repo', sources });
 ```
 */
async function writeNote({
  work,
  cwd,
  sources,
}: {
  readonly work: readonly HeavyWork[];
  readonly cwd: string;
  readonly sources: NoteSources;
},): Promise<string | typeof NO_NOTE> {
  /**
   Whether a `git worktree add` runs already, asked only when the command starts one:
   alone, one is not heavy.
   */
  const addRuns = work.some(function addsAWorktree(one,) {
    return one.kind === 'worktree-add';
  },)
    && await aWorktreeAddRuns({
      sources: sources.load,
      files: sources.files,
    },);
  /**
   Heavy work of this call.
   */
  const heavy = work.filter(function isHeavyNow(one,) {
    return (one.kind !== 'worktree-add') || addRuns;
  },);
  /**
   The first of it, whose folder is the one looked at.
   */
  const [first,] = heavy;
  if (first === undefined)
    return NO_NOTE;
  /**
   What is how busy, at the folder the first heavy work starts in.
   */
  const busy = await busyParts({
    sources: sources.load,
    folder: first.folderKnown ? first.cwd : cwd,
    home: sources.files
      .home,
  },);
  if (busy.length === 0)
    return NO_NOTE;
  /**
   Where each heavy work can run, each said once.
   */
  const places = await Promise.all(heavy.map(async function place(one,) {
    return await elsewhereOf({
      work: one,
      callCwd: cwd,
      files: sources.files,
    },);
  },),);
  /**
   What is busy, in one phrase.
   */
  const parts = busy.join(', ',);
  /**
   The places, each said once.
   */
  const offered = [...new Set(places,),].join('; ',);
  return `This computer is loaded: ${parts} (the line is ${String(LXO_THRESHOLD_PERCENT,)}%). This call runs as asked; ${offered}`;
}

/**
 Waits for a note, and no longer than its bound.

 @param note - note being written

 @param deadlineMs - longest to wait

 @returns the note, or {@link NO_NOTE} when the bound ends first

 @example
 ```ts
 await withinBound({ note: writeNote({ work, cwd, sources }), deadlineMs: 5_000 });
 ```
 */
async function withinBound({
  note,
  deadlineMs,
}: {
  readonly note: Promise<string | typeof NO_NOTE>;
  readonly deadlineMs: number;
},): Promise<string | typeof NO_NOTE> {
  /**
   Ends the wait for the bound once the note is made.
   */
  const made = new AbortController();
  /**
   Waits out the bound.

   @returns that there is no note
   */
  async function bound(): Promise<typeof NO_NOTE> {
    await setTimeout(
      deadlineMs,
      undefined,
      { signal: made.signal, },
    );
    l.warn(`no note: the computer was not read within ${String(deadlineMs,)} ms`,);
    return NO_NOTE;
  }
  /**
   Ends the timer however the wait ends.
   */
  using _timer = {
    [Symbol.dispose]: function stop(): void {
      made.abort();
    },
  };
  return await Promise.race([
    note,
    bound(),
  ],);
}

/**
 The note of one command line, when it starts heavy work on a loaded computer.

 A command that starts no heavy work pays for the reading of its words and nothing else:
 the computer is read only afterwards.
 Never fails and never outlasts its bound: a note that cannot be made is no note.

 @param command - command line of the call

 @param cwd - folder the call starts in

 @param sources - what to read, this computer by default

 @returns the note, one line, or {@link NO_NOTE}

 @example
 ```ts
 await noteBeforeHeavyWork({ command: 'cargo test', cwd: '/repo' });
 ```
 */
async function noteBeforeHeavyWork({
  command,
  cwd,
  sources = noteSourcesOfThisComputer(),
}: {
  readonly command: string;
  readonly cwd: string;
  readonly sources?: NoteSources;
},): Promise<string | typeof NO_NOTE> {
  try {
    /**
     Heavy work the words start.
     */
    const work = await readHeavyWork({
      command,
      cwd,
      files: sources.files,
    },);
    if (work.length === 0)
      return NO_NOTE;
    return await withinBound({
      note: writeNote({
        work,
        cwd,
        sources,
      },),
      deadlineMs: sources.deadlineMs,
    },);
  }
  catch (error: unknown) {
    l.warn(`no note: ${caughtValueText(error,)}`,);
    return NO_NOTE;
  }
}

//endregion Note

export {
  noteBeforeHeavyWork,
  NO_NOTE,
  NOTE_DEADLINE_MS,
  noteSourcesOfThisComputer,
};
export type { NoteSources, };
