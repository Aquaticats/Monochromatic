/**
 The work a run started, told from the work that merely stands where the run worked: one process's start on the machine's own clock
 against the boot clock the run's own start was read on, and the words a line or a note needs to name it.

 The owner's rule, decided by the coordinating session on 2026-12-08: a process that started before this run started is not this
 run's work, and the launcher never waits for it and never wakes a run for it. It says one line about such a process and goes on as if
 it were not there. On 2026-12-08 three runs of one round each waited hours for a lock-holding process a test of that round had left
 in its worktree during the round's first run, and the waits were what kept the round's name, and its slot, taken.

 The two clocks: a process's start is `/proc/<pid>/stat`'s `starttime`, counted in ticks of `USER_HZ` since the machine booted, which
 is the clock `/proc/uptime` reads. The run's start is the same clock, read once by its launcher before the unit was asked to start,
 so the comparison needs no wall clock and no clock step can move it.

 @module
 */

import { join, } from 'node:path';
import { errorCodeOf, } from './error-code-of.ts';
import {
  type ReadsOfAProcessFolder,
  READS_OF_A_PROCESS_FOLDER,
} from './reads-of-a-process-folder.ts';

/**
 How many ticks of the boot clock one second holds: `/proc/<pid>/stat`'s `starttime` and `/proc/uptime` are in `USER_HZ`, which the
 kernel fixes at 100 on every Linux (time(7), "the kernel constant `USER_HZ` is always 100"), whatever the kernel's own tick rate is.
 */
export const USER_HZ = 100;

/**
 Milliseconds one second of the boot clock holds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 How many words of a process's command line a line or a note names. A longer head stops being read in a line, and the whole of it is
 in the process folder for a person who needs more.
 */
const COMMAND_WORDS_NAMED = 6;

/**
 Characters of a process's command line a line or a note keeps, which is one line of a log and no more.
 */
const COMMAND_CHARACTERS_NAMED = 120;

/**
 One process the kernel reports, with the words a reader acts on.
 */
export type OwnWorkProcess = {
  /**
   Its process number.
   */
  readonly pid: number;

  /**
   The kernel's short name for the program it runs.
   */
  readonly command: string;

  /**
   The first words of its command line, which is what tells one `node` of a run's from another.
   */
  readonly commandHead: string;

  /**
   How long it has been running, in seconds.
   */
  readonly ageSeconds: number;

  /**
   The unit or scope it is in, as its cgroup's own name, or empty text when that could not be read.
   */
  readonly unitName: string;

  /**
   When it started on the machine's boot clock, in seconds since the boot, which a wake note leaves behind so the next launch of
   the same run knows this process has had its one wake.
   */
  readonly startedSecondsAfterBoot: number;
};

/**
 What one look at a run's work answered: the processes this run started, and the ones that stood there before it did.
 */
export type LookAtTheRunsWork = {
  /**
   The processes this run started, which its launcher may wait for and wake the run about.
   */
  readonly startedByTheRun: readonly OwnWorkProcess[];

  /**
   The processes that started before this run did, which are no work of its: never waited for, never a reason to wake.
   */
  readonly olderThanTheRun: readonly OwnWorkProcess[];
};

/**
 Reads the machine's boot clock, which is the clock a process's start is on.

 @param processFolder - the folder holding one entry per process, whose own `uptime` record is read

 @param reads - how one record is read, which a test replaces

 @returns seconds since the machine booted, or nothing when that record could not be read

 @example
 ```ts
 const boot = await uptimeSecondsIn({ processFolder: '/proc' });
 ```
 */
export async function uptimeSecondsIn({
  processFolder,
  reads = READS_OF_A_PROCESS_FOLDER,
}: {
  readonly processFolder: string;
  readonly reads?: ReadsOfAProcessFolder;
},): Promise<number | undefined> {
  try {
    /**
     The first field of the record, which is the time since the boot with hundredths of a second.
     */
    const [seconds,] = (await reads.text(join(
      processFolder,
      'uptime',
    ),)).trim()
      .split(' ',);
    /**
     The boot clock as a number.
     */
    const shown = Number(seconds,);
    // A record that holds no number is no clock, so a caller that cannot tell when a process started reads no work as this run's.
    return Number.isFinite(shown,) ? shown : undefined;
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return undefined;
    }
    throw error;
  }
}

/**
 Reads when a process started, from its own `stat` record's `starttime`.

 A `stat` record begins with the process's command in parentheses, which may itself hold a space or a `)`, so the fields are counted
 from the last `)`: `starttime` is the twentieth field after it, and it is the twenty-second of the record.

 @param stat - the process's `stat` record

 @returns seconds since the boot, or nothing when the record holds no such field

 @example
 ```ts
 const started = startedSecondsAfterBootIn({ stat: statOfAProcess });
 ```
 */
export function startedSecondsAfterBootIn({
  stat,
}: {
  readonly stat: string;
},): number | undefined {
  /**
   Where the command's own parentheses end, which is where the counted fields begin.
   */
  const close = stat.lastIndexOf(')',);
  if (close < 0) {
    return undefined;
  }
  /**
   The fields after the command, of which `starttime` is the twentieth.
   */
  const fields = stat.slice(close + 1,)
    .trim()
    .split(/\s+/,);
  /**
   The field itself, as a number of ticks.
   */
  const ticks = Number(fields[19],);
  return Number.isFinite(ticks,) ? (ticks / USER_HZ) : undefined;
}

/**
 Reads the unit or scope a process is in, from its own `cgroup` record.

 The record names the cgroup of every hierarchy the process belongs to; the one this package cares about is the deepest name under
 `system.slice` or `user.slice`, such as `pi-<a run>.service` or `run-p<number>-i<number>.scope`.

 @param cgroup - the process's `cgroup` record

 @returns that name, or empty text when the record names no such cgroup

 @example
 ```ts
 const unit = unitNameIn({ cgroup: cgroupOfAProcess });
 ```
 */
export function unitNameIn({
  cgroup,
}: {
  readonly cgroup: string;
},): string {
  /**
   The last component of every path the record names, deepest first as they are written.
   */
  const names = cgroup.split('\n',)
    .map(function lastComponentOf(line,) {
      return line.trim()
        .split(':',)
        .at(-1,)
        ?.split('/')
        .filter(function isAName(component,) {
          return component !== '';
        },)
        .at(-1,)
        ?? '';
    },)
    .filter(function isAUnitOrScope(name,) {
      return name.endsWith('.service',) || name.endsWith('.scope',);
    },);
  return names.at(-1,) ?? '';
}

/**
 Reads the first words of a process's command line, which is what tells two of a run's `node` processes apart.

 @param cmdline - the process's `cmdline` record, whose words the kernel separates with a null byte

 @returns the head of the command line, shorter than the one line it is printed in

 @example
 ```ts
 const head = commandHeadIn({ cmdline: 'node\0/tmp/a.ts\0' });
 ```
 */
export function commandHeadIn({
  cmdline,
}: {
  readonly cmdline: string;
},): string {
  /**
   The words the kernel wrote, of which the first few are read.
   */
  const words = cmdline.split('\0',)
    .filter(function isAWord(word,) {
      return word !== '';
    },)
    .slice(
      0,
      COMMAND_WORDS_NAMED,
    );
  /**
   The words as one line, cut to what a line of a log holds.
   */
  const shown = words.join(' ',);
  return (shown.length > COMMAND_CHARACTERS_NAMED)
    ? `${shown.slice(
      0,
      COMMAND_CHARACTERS_NAMED,
    )}…`
    : shown;
}

/**
 Reads one record of a process, which a process that ended before or during the read answers with nothing.

 @param path - the record's own path

 @param reads - how one record is read, which a test replaces

 @returns the text the record holds, or nothing when the process is gone

 @example
 ```ts
 const stat = await recordOrNothingIn('/proc/12/stat');
 ```
 */
async function recordOrNothingIn(
  path: string,
  reads: ReadsOfAProcessFolder,
): Promise<string | undefined> {
  try {
    return await reads.text(path,);
  }
  catch (error) {
    if (SKIPPED_PROCESS_CODES.has(errorCodeOf(error,),)) {
      return undefined;
    }
    throw error;
  }
}

/**
 The failures that mean a process is none of this run's business: its folder is gone, is not a folder, or may not be read by this
 account, which a process that ended between two reads answers as well.
 */
const SKIPPED_PROCESS_CODES: ReadonlySet<string> = new Set<string>([
  MISSING_PATH_CODE,
  'ESRCH',
  'ENOTDIR',
  'EACCES',
  'EPERM',
]);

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
  if (whole < 60) {
    return `${String(whole,)} s`;
  }
  /**
   The whole minutes it has run.
   */
  const minutes = Math.floor(whole / 60,);
  if (minutes < 60) {
    return `${String(minutes,)} min`;
  }
  /**
   The whole hours it has run, and the minutes left over.
   */
  const hours = Math.floor(minutes / 60,);
  if (hours < 24) {
    const left = minutes % 60;
    return (left === 0)
      ? `${String(hours,)} h`
      : `${String(hours,)} h ${String(left,)} min`;
  }
  /**
   The whole days it has run, and the hours left over.
   */
  const days = Math.floor(hours / 24,);
  const leftHours = hours % 24;
  return (leftHours === 0)
    ? `${String(days,)} d`
    : `${String(days,)} d ${String(leftHours,)} h`;
}

/**
 Says one process as the words a line or a note names it with: its number, how long it has run, the unit or scope it is in, and the
 head of its command line.

 @param process - the process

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
   What the words say about the unit or scope, which a process whose cgroup could not be read leaves out.
   */
  const where = (process.unitName === '')
    ? ''
    : `, in ${process.unitName.endsWith('.service',) ? 'unit' : 'scope'} ${process.unitName}`;
  return `process ${String(process.pid,)}, running ${durationOf({ seconds: process.ageSeconds, },)}${where}, first words "${process.commandHead}"`;
}

/**
 Reads one process's records into the words a line or a note carries.

 @param request - the folder holding one entry per process, the process's entry, how long it has run, and the kernel's short name for it

 @returns the process as a reader meets it, or nothing for one that is gone

 @example
 ```ts
 const process = await ownWorkProcessIn({ processFolder: '/proc', entry: '12', ageSeconds: 600, command: 'node' });
 ```
 */
export async function ownWorkProcessIn({
  processFolder,
  entry,
  ageSeconds,
  command,
  reads = READS_OF_A_PROCESS_FOLDER,
}: {
  readonly processFolder: string;
  readonly entry: string;
  readonly ageSeconds: number;
  readonly command: string;
  readonly reads?: ReadsOfAProcessFolder;
},): Promise<OwnWorkProcess | undefined> {
  /**
   Every record this module reads of the process, each read on its own: a record a process's folder does not keep leaves that one
   answer empty rather than dropping the process, because a process that is really there and cannot be placed is read as this run's
   own rather than as no work at all.
   */
  const stat = await recordOrNothingIn(
    join(
      processFolder,
      entry,
      'stat',
    ),
    reads,
  );
  const cgroup = await recordOrNothingIn(
    join(
      processFolder,
      entry,
      'cgroup',
    ),
    reads,
  );
  const cmdline = await recordOrNothingIn(
    join(
      processFolder,
      entry,
      'cmdline',
    ),
    reads,
  );
  return {
    pid: Number(entry,),
    command,
    commandHead: commandHeadIn({ cmdline: cmdline ?? '', },),
    ageSeconds,
    unitName: unitNameIn({ cgroup: cgroup ?? '', },),
    startedSecondsAfterBoot: ((stat === undefined) ? 0 : (startedSecondsAfterBootIn({ stat, },) ?? 0)),
  };
}

/**
 Reads what one look at a run's work answers: every matching process read, aged on the boot clock, and split into the processes this
 run started and the ones that stood there before it did.

 A matching process whose start cannot be read is read as this run's own, because one wait too many is the smaller harm: dropping
 work the run really started is what leaves a run's result unread.

 @param matching - the processes whose working folder is the run's, as the folder read named them

 @param processFolder - the folder holding one entry per process, whose records are read here

 @param uptimeSeconds - the machine's boot clock now, which every process's start is on

 @param runStartedSecondsAfterBoot - the same clock as it read when this run's launcher asked its unit to start

 @param reads - how one record is read, which a test replaces

 @returns the two lists a line and a note are written from

 @example
 ```ts
 const look = await lookAtTheRunsWork({ matching: [{ pid: 12, command: 'node' }], processFolder: '/proc', uptimeSeconds: 9_000, runStartedSecondsAfterBoot: 8_000 });
 ```
 */
export async function lookAtTheRunsWork({
  matching,
  processFolder,
  uptimeSeconds,
  runStartedSecondsAfterBoot,
  reads = READS_OF_A_PROCESS_FOLDER,
}: {
  readonly matching: readonly { readonly pid: number; readonly command: string }[];
  readonly processFolder: string;
  readonly uptimeSeconds: number | undefined;
  readonly runStartedSecondsAfterBoot: number | undefined;
  readonly reads?: ReadsOfAProcessFolder;
},): Promise<LookAtTheRunsWork> {
  /**
   Each matching process, read all at once: one process's records wait on nothing another's do.
   */
  const read = await Promise.all(matching.map(async function ofProcess(process,) {
    return await ownWorkProcessIn({
      processFolder,
      entry: String(process.pid,),
      ageSeconds: 0,
      command: process.command,
      reads,
    },);
  },));
  /**
   The processes that are there now, each aged from its own start on the boot clock.
   */
  const present = read.filter(function isThere(process,): process is OwnWorkProcess {
    return process !== undefined;
  },)
    .map(function aged(process,) {
      return {
        ...process,
        ageSeconds: ((uptimeSeconds === undefined) || (process.startedSecondsAfterBoot === 0))
          ? 0
          : Math.max(
            0,
            uptimeSeconds - process.startedSecondsAfterBoot,
          ),
      };
    },);
  return {
    startedByTheRun: present.filter(function isTheRunsOwn(process,) {
      return (process.startedSecondsAfterBoot === 0)
        || (runStartedSecondsAfterBoot === undefined)
        || (process.startedSecondsAfterBoot >= runStartedSecondsAfterBoot);
    },),
    olderThanTheRun: present.filter(function stoodThereBefore(process,) {
      return (process.startedSecondsAfterBoot !== 0)
        && (runStartedSecondsAfterBoot !== undefined)
        && (process.startedSecondsAfterBoot < runStartedSecondsAfterBoot);
    },),
  };
}
