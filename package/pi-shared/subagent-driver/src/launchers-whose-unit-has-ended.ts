/**
 The launchers that are still running although the unit they started has ended: they wait on a waiter that never hears the unit
 end, they make the pool gate answer `ALREADY RUNNING` for that run's name, and they hold that run's slot until someone ends them.

 A launcher is a process whose command line names one of this package's launcher entries, and its unit is `pi-<the name it was
 given>`. The process table, the unit's state and the signal are the seams: a test hands over what `ps` would have printed, what
 systemd would have said, and records what it would have signalled, so no test signals a process of the machine it runs on.

 @module
 */

import { basename, } from 'node:path';
import type { ProcessUnderARun, } from './processes-under-a-pi-run.ts';
import { SECONDS_PER_MINUTE, } from './overdue-constants.ts';
import { unitNameOfGiven, } from './running-pi-units.ts';

/**
 The signal a launcher past its unit is ended with: the polite one, so a launcher holding a file open still closes it.
 */
export const STOP_SIGNAL = 'SIGTERM';

/**
 Seconds a launcher must have been running before it counts as one that outlived its unit, when the caller names no age. A
 launcher makes a worktree before its unit exists, which takes minutes: the wrapper's `git worktree add` copies the checkout's
 ignored files, and a loaded machine stretches that. An hour is a bound rather than a measurement: below it, a launcher whose unit
 has not been made yet reads as one whose unit has ended.
 */
export const LAUNCHER_MINIMUM_AGE_SECONDS = 3_600;

/**
 Seconds after a run's summary was written in which the launcher that started that run may still be clearing up, so a launcher
 whose run is over is named only once its own last steps had their time.

 Seven minutes, which is the longest the launcher's own last steps may take, each with a bound of its own: the wait for the work the
 run left running (five minutes, `OWN_WORK_GRACE_SECONDS`), one git question about the worktree (two minutes,
 `GIT_TIMEOUT_SECONDS`), and the reads between them. A launcher that is still working through those at the moment a listing asks is
 no launcher that outlived its run, and naming it would end a clearing half done: the scratch folder it clears beside `keep/` and
 the worktree it weighs are the run's own record.
 */
export const RUN_ENDED_GRACE_SECONDS = 420;

/**
 One launcher process, as the process table describes it.
 */
export type LauncherProcess = {
  /**
   The name of the run it started.
   */
  readonly name: string;

  /**
   The launcher's process number.
   */
  readonly pid: number;

  /**
   The process number of the process that started it.
   */
  readonly parentPid: number;

  /**
   How long it has been running, in seconds.
   */
  readonly elapsedSeconds: number;

  /**
   Its command line.
   */
  readonly command: string;
};

/**
 Reads the words of a command line, which `ps` prints joined by single spaces.

 @param command - the command line, as `ps` printed it

 @returns the words it holds, empty for a blank line

 @example
 ```ts
 const words = wordsInCommand({ command: 'node /runs/launcher.ts --name=a', },);
 ```
 */
export function wordsInCommand({ command, }: { readonly command: string },): readonly string[] {
  return command.split(' ',)
    .filter(function isAWord(word,) {
      return word !== '';
    },);
}

/**
 Reads the value of one option out of the words of a command line.

 @param words - the command line's words

 @param option - the option, with its equals sign

 @returns the value, or empty text when the words do not carry that option

 @example
 ```ts
 const name = optionWordOf({ words: ['node', 'launcher.ts', '--name=a',], option: '--name=', },);
 ```
 */
export function optionWordOf({
  words,
  option,
}: {
  readonly words: readonly string[];
  readonly option: string;
},): string {
  return words.find(function startsWithOption(word,) {
    return word.startsWith(option,);
  },)
    ?.slice(option.length,)
    ?? '';
}

/**
 Reads every launcher process the table holds.

 @param table - the process table, as `ps` printed it

 @param launcherEntryNames - the basenames a launcher is run as

 @returns one entry per launcher, in the order the table listed them

 @example
 ```ts
 const launchers = launchersIn({ table, launcherEntryNames: ['start-pi-run-in-a-worktree.ts'], },);
 ```
 */
export function launchersIn({
  table,
  launcherEntryNames,
}: {
  readonly table: readonly ProcessUnderARun[];
  readonly launcherEntryNames: readonly string[];
},): readonly LauncherProcess[] {
  return table.flatMap(function ofProcess(process,) {
    /**
     The words of its command line.
     */
    const words = wordsInCommand({ command: process.command, },);
    // A launcher's entry is a path, and its basename is what names it: `ps` prints the whole word the kernel holds.
    if (!words.some(function runsALauncher(word,) {
      return launcherEntryNames.includes(basename(word,),);
    },)) {
      return [];
    }
    /**
     The name of the run it started, which a launcher without one started nothing.
     */
    const name = optionWordOf({
      words,
      option: '--name=',
    },);
    return (name === '')
      ? []
      : [{
        name,
        pid: process.pid,
        parentPid: process.parentPid,
        elapsedSeconds: process.elapsedSeconds,
        command: process.command,
      },];
  },);
}

/**
 Reads the processes that are children of a launcher.

 @param table - the process table, as `ps` printed it

 @param parentPid - the launcher's process number

 @returns its children, in the order the table listed them

 @example
 ```ts
 const children = childrenOf({ table, parentPid: 12, },);
 ```
 */
export function childrenOf({
  table,
  parentPid,
}: {
  readonly table: readonly ProcessUnderARun[];
  readonly parentPid: number;
},): readonly ProcessUnderARun[] {
  return table.filter(function isChild(process,) {
    return process.parentPid === parentPid;
  },);
}

/**
 One launcher whose unit has ended.
 */
export type LauncherPastItsUnit = {
  /**
   The launcher.
   */
  readonly launcher: LauncherProcess;

  /**
   The state systemd answered for its unit, or empty text when it answered nothing.
   */
  readonly unitState: string;

  /**
   The processes it started, which are its waiter and that waiter's own children.
   */
  readonly children: readonly ProcessUnderARun[];

  /**
   Which of the two things this launcher outlived, which a reader acts on differently: a unit that ended and left its launcher
   behind, or a run whose own record says it ended while the launcher went on holding the round's name.
   */
  readonly found: WhatOutlived;
};

/**
 What a launcher outlived: its unit, or the run its unit was started for.
 */
export type WhatOutlived =
  | {
    /**
     The unit the launcher started has ended, which is what a launcher that never heard it end looks like.
     */
    readonly by: 'unit-ended';
  }
    | {
    /**
     The run itself has ended: its newest run folder holds a summary, and no unit of that run is active. This is the launcher a
     round's next start is refused `ALREADY RUNNING` by after the run is over.
     */
      readonly by: 'run-ended';

    /**
     The run folder that holds the summary, as the runs folder names it.
     */
      readonly runFolder: string;

    /**
     How long ago that summary was written, in seconds, which is how long ago the run ended.
     */
      readonly summaryAgeSeconds: number;
    };

/**
 A summary the newest finished run of one name left, and how long ago it was written.
 */
export type SummaryOfTheNewestFinishedRun = {
  /**
   The run folder that holds the summary, as the runs folder names it.
   */
  readonly runFolder: string;

  /**
   How long ago the summary was written, in seconds.
   */
  readonly summaryAgeSeconds: number;
};

/**
 The answer of a caller that reads no runs folder: no run of that name left a summary it can read, so the launcher it describes is
 named by its unit alone.
 */
export const NO_RUN_RECORD: unique symbol = Symbol('the newest finished run of that name left no summary to read',);

/**
 Reads no run's record, for a caller that reads no runs folder.

 @returns the one answer such a caller can give

 @example
 ```ts
 const summary = await noRunRecord();
 ```
 */
function noRunRecord(): Promise<typeof NO_RUN_RECORD> {
  return Promise.resolve(NO_RUN_RECORD,);
}

/**
 Reads the launchers whose unit has ended, among those old enough to have made one.

 An answer that names no state is not an end: a manager that could not be asked says nothing about the unit, and a launcher it
 could not describe is not one this command may end. A unit that reads as running is no launcher this names at all, whichever of the
 two cases the run's own record would tell: a run whose unit still runs is a run that is still going.

 The run's own record is asked of a launcher younger than `minimumAgeSeconds`, because that age is what a launcher's own silence
 about its unit costs otherwise: a launcher that has not made its unit yet reads as one whose unit has ended. A summary written after
 that launcher started, and older than the grace, is a run that ended under this launcher's own unit, so the launcher is named at once
 rather than an hour from now, and the line says which of the two it outlived.

 @param launchers - the launcher processes

 @param minimumAgeSeconds - how long a launcher must have been running to count

 @param unitStateOf - asks systemd what state a unit is in, which a test replaces

 @param stateIsRunning - says whether a state means the unit is still running

 @param childrenOfParent - reads the processes a launcher started

 @param readSummaryOfTheNewestFinishedRun - reads the newest finished run folder of a launcher's name and how long ago its summary was
 written, which a test replaces

 @param runEndedGraceSeconds - seconds a launcher has to clear up after its run's summary before the listing names it

 @returns one entry per launcher that outlived its unit or its run, and none for a launcher whose unit may still run

 @example
 ```ts
 const past = await launchersPastTheirUnits({ launchers, minimumAgeSeconds: 3_600, unitStateOf, stateIsRunning, childrenOfParent, },);
 ```
 */
export async function launchersPastTheirUnits({
  launchers,
  minimumAgeSeconds,
  unitStateOf,
  stateIsRunning,
  childrenOfParent,
  readSummaryOfTheNewestFinishedRun = noRunRecord,
  runEndedGraceSeconds = RUN_ENDED_GRACE_SECONDS,
}: {
  readonly launchers: readonly LauncherProcess[];
  readonly minimumAgeSeconds: number;
  readonly unitStateOf: (unitName: string) => Promise<string>;
  readonly stateIsRunning: (state: string) => boolean;
  readonly childrenOfParent: (pid: number) => readonly ProcessUnderARun[];
  readonly readSummaryOfTheNewestFinishedRun?: (
    launcher: LauncherProcess,
  ) => Promise<SummaryOfTheNewestFinishedRun | typeof NO_RUN_RECORD>;
  readonly runEndedGraceSeconds?: number;
},): Promise<readonly LauncherPastItsUnit[]> {
  /**
   The state of each launcher's unit, asked all at once: one question is about one unit and waits on nothing else.
   */
  const states = await Promise.all(launchers.map(function ofLauncher(launcher,) {
    return unitStateOf(unitNameOfGiven({ name: launcher.name, },),);
  },));
  /**
   What each launcher outlived, or nothing for one whose unit may still run, whose state could not be read, or whose run's record
   says it is still clearing up.
   */
  const past = await Promise.all(launchers.map(
    async function ofLauncher(
      launcher,
      index,
    ): Promise<readonly LauncherPastItsUnit[]> {
      /**
       The state systemd answered for its unit.
       */
      const unitState = states[index] ?? '';
      // A manager that answered nothing describes no unit, and a unit that reads as running is a run still going: neither is a
      // launcher this command may name or end.
      if ((unitState === '') || stateIsRunning(unitState,)) {
        return [];
      }
      /**
       The processes the launcher started.
       */
      const children = childrenOfParent(launcher.pid,);
      if (launcher.elapsedSeconds >= minimumAgeSeconds) {
        return [{
          launcher,
          unitState,
          children,
          found: { by: 'unit-ended', },
        },];
      }
      /**
       What the newest finished run of this name left, when the runs folder holds one.
       */
      const summary = await readSummaryOfTheNewestFinishedRun(launcher,);
      // The summary has to have been written after this launcher started, or it is an earlier attempt's and this launcher has not
      // made its unit yet; and it has to be older than the grace, or the launcher is still clearing up after it.
      if (
        ((typeof summary) === 'symbol')
          || (!(summary.summaryAgeSeconds < launcher.elapsedSeconds))
          || (summary.summaryAgeSeconds < runEndedGraceSeconds)
      ) {
        return [];
      }
      return [{
        launcher,
        unitState,
        children,
        found: {
          by: 'run-ended',
          runFolder: summary.runFolder,
          summaryAgeSeconds: summary.summaryAgeSeconds,
        },
      },];
    },
  ),);
  return past.flat();
}

/**
 Says one launcher past its unit as the line a reader acts on.

 @param launcher - the launcher process

 @param unitState - the state systemd answered for its unit

 @param children - the processes it started

 @param found - whether the unit ended or the run did, which the line says

 @returns the line: what it outlived, the unit's state, the launcher's age and its children

 @example
 ```ts
 const line = launcherLineOf({ launcher, unitState: 'inactive', children: [], found: { by: 'unit-ended' }, },);
 ```
 */
export function launcherLineOf({
  launcher,
  unitState,
  children,
  found,
}: LauncherPastItsUnit,): string {
  /**
   What each child runs, as `pid:program`.
   */
  const childText = children.map(function described(child,) {
    /**
     The words of the child's command line.
     */
    const words = wordsInCommand({ command: child.command, },);
    return `${String(child.pid,)}:${words[0]
      ?.split('/')
      .at(-1,)
      ?? '?'}`;
  },)
    .join(' ',);
  /**
   What this launcher outlived, in the words a reader decides with.
   */
  const head = (found.by === 'run-ended')
    ? `${launcher.name}: its run ended ${String(Math.round(found.summaryAgeSeconds / SECONDS_PER_MINUTE,),)} min ago (run folder ${found.runFolder}, whose summary was written then), and no unit of it is active (unit ${unitState})`
    : `${launcher.name}: unit ${unitState}`;
  return `${head}, launcher ${String(launcher.pid,)} started ${
    String(Math.round(launcher.elapsedSeconds / SECONDS_PER_MINUTE,),)
  } min ago, children ${(childText === '') ? 'none' : childText}`;
}

/**
 Reads the processes one launcher past its unit is ended by, children first.

 A launcher's waiter follows the unit, and ending the launcher alone can leave the waiter holding the unit's name in its parent's
 place, so each child is signalled before the launcher itself.

 @param launcher - the launcher process

 @param children - the processes it started

 @returns the process numbers to signal, in that order

 @example
 ```ts
 const targets = stopTargetsOf({ launcher, unitState: 'inactive', children: [], },);
 ```
 */
export function stopTargetsOf({
  launcher,
  children,
}: LauncherPastItsUnit,): readonly number[] {
  return [
    ...children.map(function pidOf(child,) {
      return child.pid;
    },),
    launcher.pid,
  ];
}

/**
 Ends one process, whichever way the caller signals.

 @param pid - the process number

 @param signal - the signal's name

 @example
 ```ts
 signalProcess({ pid: 12, signal: STOP_SIGNAL, });
 ```
 */
export type SignalProcess = (request: {
  readonly pid: number;
  readonly signal: string;
}) => void;

/**
 Says what a signal that failed to reach a process reports.

 @param pid - the process number

 @param caught - what the signal threw

 @returns the line to print

 @example
 ```ts
 const line = signalFailureLineOf({ pid: 12, caught: new Error('no such process'), },);
 ```
 */
export function signalFailureLineOf({
  pid,
  caught,
}: {
  readonly pid: number;
  readonly caught: unknown;
},): string {
  return `  could not signal ${String(pid,)}: ${String(caught,)}`;
}

/**
 Ends every launcher past its unit, children first, and says what could not be signalled.

 @param past - the launchers to end

 @param signal - how one process is signalled, which a test replaces

 @returns one line per process that could not be signalled

 @example
 ```ts
 const failures = stopLaunchers({ past, signal: signalProcess, },);
 ```
 */
export function stopLaunchers({
  past,
  signal,
}: {
  readonly past: readonly LauncherPastItsUnit[];
  readonly signal: SignalProcess;
},): readonly string[] {
  /**
   The lines about what could not be signalled.
   */
  const failures: string[] = [];
  for (const launcher of past) {
    for (const pid of stopTargetsOf(launcher,)) {
      try {
        signal({
          pid,
          signal: STOP_SIGNAL,
        },);
      }
      catch (caught) {
        failures.push(signalFailureLineOf({
          pid,
          caught,
        },),);
      }
    }
  }
  return failures;
}
