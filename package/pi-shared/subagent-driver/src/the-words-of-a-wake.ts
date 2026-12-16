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

import {
  NO_CLOCK,
  type OwnWorkProcess,
} from './own-work-of-a-run.ts';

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
 Says the run one wake was about and the processes it named, as the record its note's folder keeps.

 @param runStartedSecondsAfterBoot - the boot clock the launcher that made the note read for its run's own start

 @param processes - the processes the note names

 @returns the record's text: the run's own start on its first line, then one process per line, as its number and the boot clock it
 started on

 @example
 ```ts
 const record = wokenAboutRecordOf({ runStartedSecondsAfterBoot: 800, processes }); // 'run-start 800\n3475704 189800\n'
 ```
 */
export function wokenAboutRecordOf({
  runStartedSecondsAfterBoot,
  processes,
}: {
  readonly runStartedSecondsAfterBoot: number;
  readonly processes: readonly OwnWorkProcess[];
},): string {
  /**
   The record's first line, which is the clock the first launcher of this run read: every launch of the same run classifies a process
   against the earliest clock it knows, so a process that began under the launcher before it stays this run's work.
   */
  const header = `${RUN_START_RECORD_FIELD} ${String(runStartedSecondsAfterBoot,)}\n`;
  /**
   The processes, one line each.
   */
  const lines = processes.map(function asLine(process,) {
    return `${String(process.pid,)} ${String(process.startedSecondsAfterBoot,)}\n`;
  },);
  return header + lines.join('',);
}

/**
 The first word of the record's first line, which says the number after it is the boot clock the first launcher of the run read.
 */
export const RUN_START_RECORD_FIELD = 'run-start';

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
  const named = namedProcessesIn({ processes: stillWorking, },);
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
   The unit or scope the process is in, as its own record named it.
   */
  const { unitName, } = process;
  /**
   Whether the process is in a unit rather than in a scope.
   */
  const isAUnit = unitName.endsWith('.service',);
  /**
   The kind of cgroup the words name.
   */
  const kind = isAUnit ? 'unit' : 'scope';
  /**
   What the words say about the unit or scope.
   */
  const where = (unitName === '')
    ? ''
    : `, in ${kind} ${unitName}`;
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
 What an earlier wake of a launch's chain named: the clock the first launcher of the run read, and the processes its note named.
 */
export type WhatAWakeNamed = {
  /**
   The boot clock the first launcher of this run read for its own start, or {@link NO_CLOCK} when no wake started this launch.
   */
  readonly runStartedSecondsAfterBoot: number | typeof NO_CLOCK;

  /**
   The processes that wake's note named, which have had their one wake.
   */
  readonly processes: readonly OwnWorkProcess[];
};

/**
 The answer for a launch that was given no prompt file of its own, which is every launch no wake started: such a launch has no note
 beside it and no record of one.
 */
export const NO_PROMPT_FILE: unique symbol = Symbol('this launch was given no prompt file of its own',);

/**
 The answer of a launch that no wake started: no clock of an earlier launcher, and no process that has had a wake.
 */
export const NO_WAKE_RECORD: WhatAWakeNamed = {
  runStartedSecondsAfterBoot: NO_CLOCK,
  processes: [],
};

/**
 Reads the number a wake's record carries for the clock a launch classified its run's work against: the clock itself, or zero for a
 clock that could not be read, which the record writes so no launch compares a process against a clock it does not have.

 @param runStartedSecondsAfterBoot - the clock this launch classified the work against

 @returns the number the record carries

 @example
 ```ts
 const written = clockRecordedFor({ runStartedSecondsAfterBoot: 1_000 }); // 1000
 ```
 */
export function clockRecordedFor({
  runStartedSecondsAfterBoot,
}: {
  readonly runStartedSecondsAfterBoot: number | typeof NO_CLOCK;
},): number {
  return ((typeof runStartedSecondsAfterBoot) === 'symbol') ? 0 : runStartedSecondsAfterBoot;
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
  readonly promptFile: string | typeof NO_PROMPT_FILE;
},): Promise<WhatAWakeNamed> {
  /**
   Whether this launch was given a prompt file of its own at all.
   */
  const hasAPromptFile = (typeof promptFile) !== 'symbol';
  if (!hasAPromptFile) {
    return NO_WAKE_RECORD;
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
     What the record holds: the clock the first launcher of the run read, then one process per line, as its number and the boot
     clock it started on.
     */
    const shown = await readFile(
      file,
      'utf8',
    );
    /**
     The record's lines, without the blank ones.
     */
    const lines = shown.split('\n',)
      .filter(function isALine(line,) {
        return line.trim() !== '';
      },);
    /**
     The record's first line, which names the run's own start on the boot clock.
     */
    const [field, clock] = (lines[0] ?? '').trim()
      .split(' ',);
    /**
     The clock it carries, which is what a resumed launch classifies a process against.
     */
    const runStartedSecondsAfterBoot = ((field === RUN_START_RECORD_FIELD) && Number.isFinite(Number(clock,)))
      ? Number(clock,)
      : NO_CLOCK;
    return {
      runStartedSecondsAfterBoot,
      processes: lines.flatMap(function asProcess(line,): readonly OwnWorkProcess[] {
        /**
         The line's own two numbers, the first of which is a process number and never the record's field.
         */
        const [pid, started] = line.trim()
          .split(' ',);
        if (pid === RUN_START_RECORD_FIELD) {
          return [];
        }
        /**
         The process number, and when it started.
         */
        const number = Number(pid,);
        /**
         When that process started on the boot clock, as the record wrote it.
         */
        const startedSecondsAfterBoot = Number(started,);
        /**
         Whether the line named a process at all, which a line of prose does not.
         */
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
      },),
    };
  }
  catch (error) {
    // A launch that no wake started has no such record, which is the empty answer; any other refusal would hide what that wake said.
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return NO_WAKE_RECORD;
    }
    throw error;
  }
}
