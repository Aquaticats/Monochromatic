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
import { entriesOrNothingIn, } from './newest-finished-run-of-a-name.ts';
import { PROCESS_ENDED_CODES, } from './process-ended-codes.ts';
import {
  type ReadsOfAProcessFolder,
  READS_OF_A_PROCESS_FOLDER,
} from './reads-of-a-process-folder.ts';
import { isDigitsOnly, } from './text-of-an-option.ts';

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
 Seconds in one minute, and minutes in one hour, which turn a process's age into the words a line carries.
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
 The position of `starttime` among the fields a `stat` record holds after its command: `state` is the first of them, and
 `starttime` is the twenty-second field of the record.
 */
const STARTTIME_FIELD_AFTER_THE_COMMAND = 19;

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 The answer for a clock that could not be read: no boot clock, or no start on it, so nothing can be placed in time.
 */
export const NO_CLOCK: unique symbol = Symbol('the clock this reading needs could not be read',);

/**
 The answer for a record a process's folder does not keep, or that a process took with it when it ended.
 */
export const NO_RECORD: unique symbol = Symbol('the process folder keeps no such record',);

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
},): Promise<number | typeof NO_CLOCK> {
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
    return Number.isFinite(shown,) ? shown : NO_CLOCK;
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return NO_CLOCK;
    }
    throw error;
  }
}

/**
 Reads when a process started, from its own `stat` record's `starttime`.

 A `stat` record begins with the process's command in parentheses, which may itself hold a space or a `)`, so the fields are counted
 from the last `)`: `starttime` is the twentieth field after it, and it is the twenty-second of the record.

 @param stat - the process's `stat` record

 @returns seconds since the boot, or {@link NO_CLOCK} when the record holds no such field

 @example
 ```ts
 const started = startedSecondsAfterBootIn({ stat: statOfAProcess });
 ```
 */
export function startedSecondsAfterBootIn({
  stat,
}: {
  readonly stat: string;
},): number | typeof NO_CLOCK {
  /**
   Where the command's own parentheses end, which is where the counted fields begin.
   */
  const close = stat.lastIndexOf(')',);
  if (close === (-1)) {
    return NO_CLOCK;
  }
  /**
   The fields after the command, of which `starttime` is the twentieth.
   */
  const fields = stat.slice(close + 1,)
    .trim()
    .split(' ',)
    .filter(function isAField(field,) {
      return field !== '';
    },);
  /**
   The field itself, as a number of ticks.
   */
  const ticks = Number(fields[STARTTIME_FIELD_AFTER_THE_COMMAND],);
  return Number.isFinite(ticks,) ? (ticks / USER_HZ) : NO_CLOCK;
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
      /**
       The path this hierarchy names, which is the last field of the line.
       */
      const path = line.trim()
        .split(':',)
        .at(-1,)
        ?? '';
      return path.split('/')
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
    },);
  /**
   The first words, which are what a line names.
   */
  const named = words.slice(
    0,
    COMMAND_WORDS_NAMED,
  );
  /**
   The words as one line, cut to what a line of a log holds.
   */
  const shown = named.join(' ',);
  /**
   The head, cut to what one line of a log holds.
   */
  const head = shown.slice(
    0,
    COMMAND_CHARACTERS_NAMED,
  );
  return (shown.length > COMMAND_CHARACTERS_NAMED)
    ? `${head}…`
    : shown;
}

/**
 Reads one record of a process, which a process that ended before or during the read answers with nothing.

 @param path - the record's own path

 @param reads - how one record is read, which a test replaces

 @returns the text the record holds, or {@link NO_RECORD} when the process is gone

 @example
 ```ts
 const stat = await recordOrNothingIn({ path: '/proc/12/stat', reads: READS_OF_A_PROCESS_FOLDER });
 ```
 */
async function recordOrNothingIn({
  path,
  reads,
}: {
  readonly path: string;
  readonly reads: ReadsOfAProcessFolder;
},): Promise<string | typeof NO_RECORD> {
  try {
    return await reads.text(path,);
  }
  catch (error) {
    if (SKIPPED_PROCESS_CODES.has(errorCodeOf(error,),)) {
      return NO_RECORD;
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
 Reads one process's records into the words a line or a note carries.

 @param processFolder - the folder holding one entry per process

 @param entry - the process's entry in that folder

 @param ageSeconds - how long it has run, when the caller already knows

 @param command - the kernel's short name for the program it runs

 @param reads - how one record is read, which a test replaces

 @returns the process as a reader meets it, or {@link NO_RECORD} for one that is gone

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
},): Promise<OwnWorkProcess | typeof NO_RECORD> {
  /**
   Every record this module reads of the process, each read on its own: a record a process's folder does not keep leaves that one
   answer empty rather than dropping the process, because a process that is really there and cannot be placed is read as this run's
   own rather than as no work at all.
   */
  /**
   The process's `stat` record, whose `starttime` places it on the boot clock.
   */
  const stat = await recordOrNothingIn({
    path: join(
      processFolder,
      entry,
      'stat',
    ),
    reads,
  },);
  /**
   The process's `cgroup` record, which names the unit or scope it is in.
   */
  const cgroup = await recordOrNothingIn({
    path: join(
      processFolder,
      entry,
      'cgroup',
    ),
    reads,
  },);
  /**
   The process's `cmdline` record, whose head a line or a note names.
   */
  const cmdline = await recordOrNothingIn({
    path: join(
      processFolder,
      entry,
      'cmdline',
    ),
    reads,
  },);
  /**
   When it started on the boot clock, which is nothing the clock could say when its record is missing.
   */
  const started = ((typeof stat) === 'symbol') ? NO_CLOCK : startedSecondsAfterBootIn({ stat, },);
  return {
    pid: Number(entry,),
    command,
    commandHead: commandHeadIn({ cmdline: ((typeof cmdline) === 'symbol') ? '' : cmdline, },),
    ageSeconds,
    unitName: unitNameIn({ cgroup: ((typeof cgroup) === 'symbol') ? '' : cgroup, },),
    startedSecondsAfterBoot: ((typeof started) === 'symbol') ? 0 : started,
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
  readonly matching: readonly {
    readonly pid: number;
    readonly command: string
  }[];
  readonly processFolder: string;
  readonly uptimeSeconds: number | typeof NO_CLOCK;
  readonly runStartedSecondsAfterBoot: number | typeof NO_CLOCK;
  readonly reads?: ReadsOfAProcessFolder;
},): Promise<LookAtTheRunsWork> {
  /**
   Each matching process, read all at once: one process's records wait on nothing another's do.
   */
  const read = await Promise.all(matching.map(async function ofProcess(process,): Promise<OwnWorkProcess | typeof NO_RECORD> {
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
    return (typeof process) !== 'symbol';
  },)
    .map(function aged(process: Readonly<OwnWorkProcess>,) {
      /**
       How long the process has run, which is nothing the clock can say when either end of it is missing.
       */
      const ageSeconds = (((typeof uptimeSeconds) === 'symbol') || (process.startedSecondsAfterBoot === 0))
        ? 0
        : Math.max(
          0,
          uptimeSeconds - process.startedSecondsAfterBoot,
        );
      return {
        ...process,
        ageSeconds,
      };
    },);
  return {
    startedByTheRun: present.filter(function isTheRunsOwn(process: Readonly<OwnWorkProcess>,) {
      return (process.startedSecondsAfterBoot === 0)
        || ((typeof runStartedSecondsAfterBoot) === 'symbol')
        || (process.startedSecondsAfterBoot >= runStartedSecondsAfterBoot);
    },),
    olderThanTheRun: present.filter(function stoodThereBefore(process: Readonly<OwnWorkProcess>,) {
      return (process.startedSecondsAfterBoot !== 0)
        && ((typeof runStartedSecondsAfterBoot) !== 'symbol')
        && (process.startedSecondsAfterBoot < runStartedSecondsAfterBoot);
    },),
  };
}

/**
 The starts a review's run name carries: this package's own `review-`, and the `kimi-review-` of the scratch runs it replaced.
 Each names the review and not the code the review reads, and a review keeps its scratch folder under that name.
 */
const REVIEW_STARTS: readonly string[] = [
  'review-',
  'kimi-review-',
];

/**
 The starts an audit's run name carries, which name the audit and not the code it reads.
 */
const AUDIT_STARTS: readonly string[] = [
  'kimi-audit-',
];

/**
 One process that works somewhere, read from the folder of process entries.
 */
export type ProcessAtAFolder = {
  /**
   The process number.
   */
  readonly pid: number;

  /**
   The folder it works in.
   */
  readonly folder: string;

  /**
   The program it runs, as the kernel's own name for it.
   */
  readonly command: string;
};

/**
 Reads the name the run's own folders carry, which is the run's name without the review or audit part it starts with.

 @param runName - the run's name

 @returns the component a folder of the run's own work carries

 @example
 ```ts
 const component = ownComponentOf({ runName: 'kimi-review-a-round-1', },);
 ```
 */
export function ownComponentOf({ runName, }: { readonly runName: string },): string {
  /**
   The start this run name carries, if it carries one.
   */
  const start = [
    ...REVIEW_STARTS,
    ...AUDIT_STARTS,
  ].find(function isTheStart(candidate,) {
    return runName.startsWith(candidate,);
  },);
  return (start === undefined)
    ? runName
    : runName.slice(start.length,);
}

/**
 Says whether a working folder is one of the run's own.

 @param folder - the folder a process works in

 @param ownFolders - the run's worktree and run folder, which are its own however they are named

 @param ownComponent - the component a folder of the run's own work carries

 @returns whether the folder is the run's own work

 @example
 ```ts
 const own = isOwnFolder({ folder: '/repo/.claude/worktrees/pi-a', ownFolders: ['/repo/.claude/worktrees/pi-a'], ownComponent: 'a', },);
 ```
 */
export function isOwnFolder({
  folder,
  ownFolders,
  ownComponent,
}: {
  readonly folder: string;
  readonly ownFolders: readonly string[];
  readonly ownComponent: string;
},): boolean {
  /**
   The folder's own components, so a folder whose name merely holds the run's name is no match.
   */
  const components = folder.split('/',);
  return ownFolders.some(function isTheWholeFolder(own,) {
    return (own !== '') && ((folder === own) || folder.startsWith(`${own}/`,));
  },)
    || ((ownComponent !== '') && components.includes(ownComponent,));
}

/**
 Reads the folder every process of this user works in, and the program each runs.

 The process folder is the seam: a test writes its own entries and never reads this machine's process table.

 The reads are the other seam: a test hands over a read that answers what a process that ended gives, which is the one failure a
 folder of files cannot produce.

 @param processFolder - the folder holding one entry per process, `/proc` here

 @param reads - how one record of a process is read, which a test replaces

 @returns one entry per process whose working folder could be read

 @example
 ```ts
 const processes = await processesAtTheirFolders({ processFolder: '/proc', },);
 ```
 */
export async function processesAtTheirFolders({
  processFolder,
  reads = READS_OF_A_PROCESS_FOLDER,
}: {
  readonly processFolder: string;
  readonly reads?: ReadsOfAProcessFolder;
},): Promise<readonly ProcessAtAFolder[]> {
  /**
   The entries of the process folder, of which a folder that is not there holds none: no process can be read, which is no work
   this run can claim rather than a failure that ends a run.
   */
  const entries = await entriesOrNothingIn(processFolder,);
  /**
   What each process works in, read all at once: one process's answer waits on nothing another's does.
   */
  const read = await Promise.all(entries.map(async function ofEntry(entry: string,): Promise<readonly ProcessAtAFolder[]> {
    if (!isDigitsOnly(entry,)) {
      return [];
    }
    try {
      /**
       The folder the process works in.
       */
      const folder = await reads.link(join(
        processFolder,
        entry,
        'cwd',
      ),);
      /**
       The kernel's name for the program it runs, which a process that ended before this read leaves unknown.
       */
      const command = await commandNameIn({
        processFolder,
        entry,
        reads,
      },);
      return [{
        pid: Number(entry,),
        folder,
        command,
      },];
    }
    catch (error) {
      // Another user's process, one that ended between the listing and the read, or one whose folder this account may not read,
      // works in no folder this run owns. A process list always holds such entries, and the first of them is process 1: on
      // 2026-11-11 remove-finished-worktrees ended at once because reading process 1's folder was refused.
      if (SKIPPED_PROCESS_CODES.has(errorCodeOf(error,),)) {
        return [];
      }
      throw error;
    }
  },));
  return read.flat();
}

/**
 The failures that mean a process is none of this run's business: its folder is gone, is not a folder, or may not be read by this
 account.

 A process that ended mid-scan arrives here as one of those. {@link commandNameIn} reads the `ESRCH` of a `comm` the kernel
 released as a program unknown, so it never reaches this set, while a `cwd` link that ever answered `ESRCH` is left out here
 exactly as the `ENOENT` Linux answers for a task it released, which the scan already counted as gone.
 */
/**
 Reads the kernel's name for the program one process runs.

 @param processFolder - the folder holding one entry per process

 @param entry - the process's entry in that folder

 @param reads - how one record of a process is read, which a test replaces

 @returns the program's name, or `?` when the process ended before this read

 @example
 ```ts
 const command = await commandNameIn({ processFolder: '/proc', entry: '12', reads: READS_OF_A_PROCESS_FOLDER, },);
 ```
 */
async function commandNameIn({
  processFolder,
  entry,
  reads,
}: {
  readonly processFolder: string;
  readonly entry: string;
  readonly reads: ReadsOfAProcessFolder;
},): Promise<string> {
  try {
    return (await reads.text(join(
      processFolder,
      entry,
      'comm',
    ),)).trim();
  }
  catch (error) {
    /**
     The code the operating system gave the read.
     */
    const code = errorCodeOf(error,);
    // A process that ended between the listing and this read is gone, exactly as one whose folder is already gone is: the kernel
    // answers `ESRCH` from a record whose task it released, which is no read that failed.
    if (PROCESS_ENDED_CODES.has(code,) || (code === 'ENOTDIR')) {
      return '?';
    }
    throw error;
  }
}

/**
 Reads what the run's own processes still run.

 @param runName - the run's name

 @param worktree - the worktree the run works in, which is its own however it is named

 @param runFolder - the run's folder

 @param processes - the processes read from the process folder

 @param excludingPid - the process number not to count, which is the launcher's own

 @returns one `pid command` entry per process still working for this run

 @example
 ```ts
 const working = processesStillWorkingFor({ runName: 'a', worktree: '/w/a', runFolder: '/runs/a-1', processes, excludingPid: 12, },);
 ```
 */
export function processesStillWorkingFor({
  runName,
  worktree,
  runFolder,
  processes,
  excludingPid,
}: {
  readonly runName: string;
  readonly worktree: string;
  readonly runFolder: string;
  readonly processes: readonly ProcessAtAFolder[];
  readonly excludingPid: number;
},): readonly string[] {
  /**
   The run's own folders, which are its own however they are named.
   */
  const ownFolders = [
    worktree,
    runFolder,
  ];
  /**
   The component a folder of the run's own work carries.
   */
  const ownComponent = ownComponentOf({ runName, },);
  return processes.filter(function isTheRunsWork(process,) {
    return (process.pid !== excludingPid) && isOwnFolder({
      folder: process.folder,
      ownFolders,
      ownComponent,
    },);
  },)
    .map(function described(process,) {
      return `${String(process.pid,)} ${process.command}`;
    },);
}
