/**
 The words a reader of a wake meets: how many processes a note names, the note itself, and the record beside it that says which
 processes the wake was about.

 They stand in a file of their own because they are what a person and an agent read, and the step that decides when a run is woken
 reads like the decision without them: the launcher's own step had outgrown the lines a file is allowed.

 @module
 */

import { readFile, } from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { errorCodeOf, } from './error-code-of.ts';

import type { OwnWorkProcess, } from './own-work-of-a-run.ts';

/**
 The code the operating system gives a path that is not there, which a launch no wake started answers for the record a wake leaves.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 Seconds in one minute, minutes in one hour and hours in one day, which turn a process's age into the words a line carries.
 */
const SECONDS_PER_MINUTE = 60;

/**
 Minutes in one hour.
 */
const MINUTES_PER_HOUR = 60;

/**
 Hours in one day.
 */
const HOURS_PER_DAY = 24;

/**
 How many of the run's own processes a note names. The head says what is working, and a note of thirty entries stops being read.
 */
export const OWN_WORK_NAMED_IN_A_NOTE = 5;

/**
 The record a wake leaves beside its note, holding the number and boot-clock start of every process the note was about: the launch
 that continues the note reads it, so one process never gets a second wake.

 It stands beside the note rather than inside it because the note is prose an agent reads and this is read by a program, and because a
 line of prose that a program parses breaks the day its wording changes.
 */
export const WOKEN_ABOUT_FILE_NAME = 'own-work-woken.txt';

/**
 Says the processes one wake was about, as the record its note's folder keeps.

 @param processes - the processes the note names

 @returns the record's text, one process per line, as its number and the boot clock it started on

 @example
 ```ts
 const record = wokenAboutRecordOf({ processes }); // '3475704 189800\n'
 ```
 */
export function wokenAboutRecordOf({
  processes,
}: {
  readonly processes: readonly OwnWorkProcess[];
},): string {
  return processes.map(function asLine(process,) {
    return `${String(process.pid,)} ${String(process.startedSecondsAfterBoot,)}\n`;
  },)
    .join('',);
}

/**
 Reads the note a resumed agent gets: what it left running, how long the launcher really waited for it, and what happens to it next.

 Two notes, because the two states need different words. Work that ended inside the grace is a result to read, and the agent is told
 nothing else. Work that is still running at the grace is named process by process, with the seconds the launcher really waited, and
 the note says in plain words that this is the only wake that process gets: nothing waits for it again, the work of the run's own is
 waited for inside the turn, and a leftover is ended. The note never names a clock the launcher was given rather than the seconds it
 spent, and it never promises a wake that a second launch will not make.

 @param stillWorking - the processes this run started that still run at the grace, which is empty when they have ended

 @param waitedSeconds - how long the launcher really waited for them, in seconds

 @returns the note

 @example
 ```ts
 const note = wakePromptOf({ stillWorking: [], waitedSeconds: 300, },);
 ```
 */
export function wakePromptOf({
  stillWorking,
  waitedSeconds,
}: {
  readonly stillWorking: readonly OwnWorkProcess[];
  readonly waitedSeconds: number;
},): string {
  if (stillWorking.length === 0) {
    return `The work you left running when your turn ended has now ended, after ${String(waitedSeconds,)} s. Read its results and continue your task from where you stopped.\n`;
  }
  /**
   The processes the note names, one by one.
   */
  const named = stillWorking.slice(
    0,
    OWN_WORK_NAMED_IN_A_NOTE,
  )
    .map(function described(process,) {
      return describeOwnWorkProcess({ process, },);
    },)
    .join('; ',);
  return `Work you left running when your turn ended is still running after ${String(waitedSeconds,)} s: ${named}. This is the only wake that process gets: nothing waits for it again, and a later turn that finds it still running keeps the worktree and ends the launch. Read what it produced inside this turn, and end a leftover you no longer need.\n`;
}


/**
 Names the processes a line or a note tells a reader about, as many as fit in one line of prose.

 @param processes - the processes to name

 @returns their descriptions, separated by semicolons

 @example
 ```ts
 const named = namedProcessesIn({ processes }); // 'process 3475704, running 2 h 49 min, …'
 ```
 */
export function namedProcessesIn({
  processes,
}: {
  readonly processes: readonly OwnWorkProcess[];
},): string {
  return processes.slice(
    0,
    OWN_WORK_NAMED_IN_A_NOTE,
  )
    .map(function described(process,) {
      return describeOwnWorkProcess({ process, },);
    },)
    .join('; ',);
}

/**
 Says how long a process has been running, in the words a line or a note carries: seconds below a minute, then the largest whole
 unit that fits.

 @param seconds - how long it has run

 @returns the duration, such as `47 s`, `12 min`, `3 h 5 min` or `2 d 4 h`

 @example
 ```ts
 const shown = durationOf({ seconds: 10_146 }); // '2 h 49 min'
 ```
 */
export function durationOf({ seconds, }: { readonly seconds: number },): string {
  /**
   The whole seconds it has run, never fewer than none.
   */
  const whole = Math.max(
    0,
    Math.round(seconds,),
  );
  if (whole < SECONDS_PER_MINUTE) {
    return `${String(whole,)} s`;
  }
  /**
   The whole minutes it has run.
   */
  const minutes = Math.floor(whole / SECONDS_PER_MINUTE,);
  if (minutes < MINUTES_PER_HOUR) {
    return `${String(minutes,)} min`;
  }
  /**
   The whole hours it has run, and the minutes left over.
   */
  const hours = Math.floor(minutes / MINUTES_PER_HOUR,);
  if (hours < HOURS_PER_DAY) {
    /**
     The minutes left over after the whole hours.
     */
    const left = minutes % MINUTES_PER_HOUR;
    return (left === 0)
      ? `${String(hours,)} h`
      : `${String(hours,)} h ${String(left,)} min`;
  }
  /**
   The whole days it has run, and the hours left over.
   */
  const days = Math.floor(hours / HOURS_PER_DAY,);
  /**
   The hours left over after the whole days.
   */
  const leftHours = hours % HOURS_PER_DAY;
  return (leftHours === 0)
    ? `${String(days,)} d`
    : `${String(days,)} d ${String(leftHours,)} h`;
}

/**
 Says one process as the words a line or a note names it with: its number, how long it has run, the unit or scope it is in, and the
 head of its command line.

 @param process - the process, which is read and never changed

 @returns the words, which stand inside a sentence

 @example
 ```ts
 const named = describeOwnWorkProcess({ process }); // 'process 3475704, running 2 h 49 min, in scope run-p1-i2.scope, first words "node --input-type=commonjs"'
 ```
 */
export function describeOwnWorkProcess({ process, }: {
  readonly process: OwnWorkProcess;
},): string {
  /**
   What kind of cgroup the process is in, which a process whose cgroup could not be read leaves out.
   */
  /**
   Whether the process is in a unit rather than in a scope.
   */
  const isAUnit = process.unitName.endsWith(
    '.service',
  );
  /**
   The kind of cgroup the words name.
   */
  const kind = isAUnit ? 'unit' : 'scope';
  /**
   What the words say about the unit or scope.
   */
  const where = (process.unitName === '')
    ? ''
    : `, in ${kind} ${process.unitName}`;
  /**
   How long it has run, in words a reader acts on.
   */
  const running = durationOf({ seconds: process.ageSeconds, },);
  return `process ${String(process.pid,)}, running ${running}${where}, first words "${process.commandHead}"`;
}

/**
 Says the processes that stood where the run worked before it started, as the lines a reader of the launcher acts on.

 @param runName - the run whose step is reporting

 @param processes - the processes that started before this run did

 @returns one line per process, as many as fit in the report's own prose

 @example
 ```ts
 const lines = namedStrangersIn({ runName: 'a', processes });
 ```
 */
export function namedStrangersIn({
  runName,
  processes,
}: {
  readonly runName: string;
  readonly processes: readonly OwnWorkProcess[];
},): readonly string[] {
  return processes.slice(
    0,
    OWN_WORK_NAMED_IN_A_NOTE,
  )
    .map(function described(process,) {
      return `${runName}: a process that started before this run did is not its work, so nothing waits for it: ${describeOwnWorkProcess({ process, },)}`;
    },);
}

/**
 Reads the processes an earlier wake of this launch's chain named, from the note that launch was started with.

 A wake writes its note into the run folder of the run before it, and it names every process it was about. The launch that continues
 that note holds it as its own prompt file, so the note's folder is where this reads them: a process named there has had its one wake.

 @param promptFile - the prompt file this launch was given, when it was given one

 @returns the processes that wake named, and none when this launch was not started by a wake

 @example
 ```ts
 const named = await wokenAboutIn({ promptFile: '/runs/a-1/wake-prompt.md', });
 ```
 */
export async function wokenAboutIn({
  promptFile,
}: {
  readonly promptFile: string | undefined;
},): Promise<readonly OwnWorkProcess[]> {
  if (promptFile === undefined) {
    return [];
  }
  /**
   The record that wake left beside its note.
   */
  const file = join(
    dirname(promptFile,),
    WOKEN_ABOUT_FILE_NAME,
  );
  try {
    /**
     What the record holds: one process per line, as its number and the boot clock it started on.
     */
    const shown = await readFile(
      file,
      'utf8',
    );
    return shown.split('\n',)
      .filter(function isALine(line,) {
        return line.trim() !== '';
      },)
      .flatMap(function asProcess(line,): readonly OwnWorkProcess[] {
        /**
         The two numbers the line carries.
         */
        const [pid, started] = line.trim()
          .split(' ',);
        /**
         The process number, and when it started.
         */
        const number = Number(pid,);
        const startedSecondsAfterBoot = Number(started,);
        const isAProcess = (Number.isFinite(number,)) && (Number.isFinite(startedSecondsAfterBoot,));
        if (!isAProcess) {
          return [];
        }
        return [{
          pid: number,
          command: '',
          commandHead: '',
          ageSeconds: 0,
          unitName: '',
          startedSecondsAfterBoot,
        },];
      },);
  }
  catch (error) {
    // A launch that no wake started has no such record, which is the empty answer; any other refusal would hide what that wake said.
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return [];
    }
    throw error;
  }
}
