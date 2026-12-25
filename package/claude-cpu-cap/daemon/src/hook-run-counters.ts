/**
 What a hook run is made of, read from the kernel: the run's own process and every descendant of it alive at the reading, each
 named by its process number and its start time, and the counters the watcher compares between two of its intervals.

 The counters are two pairs the kernel keeps, and this module reads them from the two files that own them:

 - `rchar` plus `wchar` of `<procRoot>/<pid>/io`, the bytes the process's thread group asked the kernel to read and to write.
   The file's own documentation says it holds the statistics "for the process and its waited-for children", and that `rchar`
   is the bytes returned by successful `read(2)` and similar calls, `wchar` those written, page cache included
   (`proc_pid_io(5)`, `https://man7.org/linux/man-pages/man5/proc_pid_io.5.html`).
 - `utime` plus `stime` of `<procRoot>/<pid>/stat`, the time this process's thread group has been scheduled in user and in
   kernel mode, and never its children's
   (`proc_pid_stat(5)`, field 14 and field 15, `https://man7.org/linux/man-pages/man5/proc_pid_stat.5.html`).

 What the two files cannot be asked to separate is stated here rather than assumed away, because it decides what the test can
 claim:

 - The time a process inherits is kept in its own fields, `cutime` and `cstime` (`proc_pid_stat(5)`, fields 16 and 17), and
   this module reads neither. `utime` and `stime` are the process's own, so a child that works moves the child's tick count and
   never its parent's.
 - The bytes a process inherits are not kept apart at all: `/proc/<pid>/io` is the thread-group path, whose reader is
   `proc_tgid_io_accounting` and which sums `signal_struct::ioac` with every thread's own accounting
   (`fs/proc/base.c`, `do_io_accounting(task, m, 1)`, `https://git.kernel.org/pub/scm/linux/kernel/git/torvalds/linux.git/plain/fs/proc/base.c`),
   and `wait_task_zombie` adds a reaped child's whole `ioac` into its parent's `signal_struct::ioac`
   (`kernel/exit.c`, `task_io_accounting_add(&psig->ioac, &p->ioac)`). So a parent's byte counters jump by a child's bytes at
   the moment that child is waited for, and no read of the file can take that back out.

 The test is unharmed by that and the reason is worth keeping: a child's bytes arriving in its parent's counters arrive only
 when the child has been waited for, which is a change of the set as well as of the counters, and this module calls a changed
 set progress. What the watcher never does is compare a process's own time against the `c*` fields, where a dead child's ticks
 would stand in for a living process's work.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { ABSENT, } from './constants.ts';
import {
  firstFieldOf,
  isMissingFile,
  readTextOrEmpty,
  textAfterLinePrefix,
} from './files.ts';
import {
  descendantsOf,
  type ProcessEntry,
  type ProcessTable,
  statPartsOf,
} from './process-table.ts';

//region One member of a run

/**
 One process of a hook run, as one reading of it answers.

 The process number alone does not name a process: the kernel gives a number back to a later process, so the start time is
 kept beside it, which is what `stat`'s field 22 holds. Two readings with the same number and the same start time are the same
 process.
 */
export type HookRunMember = Readonly<{
  /**
   Process id.
   */
  pid: number;
  /**
   Start time in clock ticks since boot, `stat` field 22, the part of a process's identity its number is not.
   */
  startTicks: number;
  /**
   Program name the kernel holds for the process, `stat`'s `comm`, at most 15 characters and read from `/proc` alone.
   */
  program: string;
  /**
   `rchar` plus `wchar` of `<procRoot>/<pid>/io`: the bytes this process asked the kernel to read and to write.
   */
  bytes: number;
  /**
   `utime` plus `stime` of `<procRoot>/<pid>/stat`: the clock ticks this process has been scheduled for.
   */
  cpuTicks: number;
}>;

/**
 What one read of one process answered.
 */
export type MemberRead =
  | Readonly<{
    /**
     The process, with its counters at the moment of the read.
     */
    state: 'read';
    member: HookRunMember;
  }>
    | Readonly<{
      /**
       The process is gone: its `stat` or `io` file is not there, which is a process that ended.
       */
      state: 'ended';
    }>
    | Readonly<{
        /**
         The process is there and one of its two files could not be read for another reason, so nothing is judged of it.
         */
      state: 'unreadable';
      pid: number;
      reason: string;
    }>;

/**
 Index of `utime` in the fields {@link statPartsOf} returns: `stat` field 14.
 */
const UTIME_FIELD = 11;

/**
 Index of `stime` in those fields: `stat` field 15.
 */
const STIME_FIELD = 12;

/**
 Index of the start time in those fields: `stat` field 22.
 */
const START_TICKS_FIELD = 19;

/**
 What a counter reads when the kernel file does not hold it, which no kernel file this package reads does.
 */
const NOT_READ = Number.NaN;

/**
 Reads one number the kernel writes as `name: value`.

 @param text - contents of a file such as `<procRoot>/<pid>/io`
 
 @param name - the field name without its colon, such as `rchar`

 @returns the number, or {@link NOT_READ} when the field is not there or holds no number

 @example
 ```ts
 ioField({ text: 'rchar: 16790\nwchar: 0\n', name: 'rchar', },); // 16790
 ```
 */
export function ioField({
  text,
  name,
}: Readonly<{
  text: string;
  name: string;
}>,): number {
  return Number(
    firstFieldOf(textAfterLinePrefix({
      text,
      prefix: `${name}:`,
    },),),
  );
}

//endregion One member of a run

/**
 What one read of one kernel file of a process answered.
 */
type CounterFileRead =
  | Readonly<{
    /**
     The file's contents.
     */
    state: 'read';
    text: string;
  }>
    | Readonly<{
      /**
       The file is not there, which is a process that ended.
       */
      state: 'ended';
    }>
    | Readonly<{
        /**
         The file is there and refuses the read, or was gone for another reason.
         */
      state: 'unreadable';
      reason: string;
    }>;

/**
 Reads one kernel file of one process, telling a process that ended from a file that refuses.

 @param file - path of the file

 @returns its contents, that the process is gone, or why the file refuses

 @example
 ```ts
 await readCounterFile({ file: '/proc/1/io', },); // { state: 'read', text: 'rchar: ...' }
 ```
 */
async function readCounterFile({ file }: Readonly<{ file: string }>,): Promise<CounterFileRead> {
  try {
    return {
      state: 'read',
      text: await readFile(
        file,
        'utf8',
      ),
    };
  } catch (error) {
    if (isMissingFile(error,)) return { state: 'ended', };
    return {
      state: 'unreadable',
      reason: caughtValueText(error,),
    };
  }
}

/**
 Turns a kernel file that is not there or that refuses into what a read of the process answers.

 @param read - what the file's read answered
 
 @param pid - the process the file belongs to

 @returns the process ended, or that the process cannot be read

 @example
 ```ts
 missingOf({ read: { state: 'ended' }, pid: 4010, },); // { state: 'ended' }
 ```
 */
function missingOf({
  read,
  pid,
}: Readonly<{
  read: Exclude<CounterFileRead, { state: 'read' }>;
  pid: number;
}>,): MemberRead {
  if (read.state === 'ended') return { state: 'ended', };
  return {
    state: 'unreadable',
    pid,
    reason: read.reason,
  };
}

//region Reading one process

/**
 Reads one process of a run: the two counters a comparison uses, and the start time that tells it from a later process the
 same number was given to.

 @param procRoot - directory of the proc filesystem, `/proc` on a live host
 
 @param pid - the process to read

 @returns the process, that it ended, or that one of its files refuses

 @example
 ```ts
 await readMember({ procRoot: '/proc', pid: 4010, },); // { state: 'read', member: { pid: 4010, startTicks: 918_273, program: 'node', bytes: 336_810, cpuTicks: 2 } }
 ```
 */
export async function readMember({
  procRoot,
  pid,
}: Readonly<{
  procRoot: string;
  pid: number;
}>,): Promise<MemberRead> {
  /**
   Directory of that process in the proc tree.
   */
  const dir = join(
    procRoot,
    String(pid,),
  );
  /**
   That process's `stat` line, or that the process is gone or its file refuses.
   */
  const stat = await readCounterFile({ file: join(
    dir,
    'stat',
  ), },);
  if (stat.state !== 'read') return missingOf({
    read: stat,
    pid,
  },);
  /**
   That process's `io` file, which holds `rchar` and `wchar`.
   */
  const io = await readCounterFile({ file: join(
    dir,
    'io',
  ), },);
  if (io.state !== 'read') return missingOf({
    read: io,
    pid,
  },);
  /**
   The name and fields of that `stat` line.
   */
  const {
    comm,
    fields,
  } = statPartsOf(stat.text,);
  /**
   The bytes the process read and wrote, and the ticks it was scheduled for.
   */
  const bytes = ioField({
    text: io.text,
    name: 'rchar',
  },) + ioField({
    text: io.text,
    name: 'wchar',
  },);
  /**
   The processor time this process's thread group used, `utime` plus `stime`, and never the `c*` pair a parent keeps for
   children it has waited for.
   */
  const cpuTicks = Number(fields[UTIME_FIELD],) + Number(fields[STIME_FIELD],);
  if (Number.isNaN(bytes,) || Number.isNaN(cpuTicks,)) {
    return {
      state: 'unreadable',
      pid,
      reason: `${dir} holds a counter this read could not find: io ${JSON.stringify(io.text,)} stat ${
        JSON.stringify(fields,)
      }`,
    };
  }
  return {
    state: 'read',
    member: {
      pid,
      startTicks: Number(fields[START_TICKS_FIELD],),
      program: comm,
      bytes,
      cpuTicks,
    },
  };
}

/**
 Tells whether a process recorded at one reading is still the same process now, by the number and the start time it was judged
 by. A number the kernel gave to another process answers false, so nothing is signalled to a process the watcher never judged.

 @param procRoot - directory of the proc filesystem
 
 @param member - the process as an earlier reading named it

 @returns whether that same process is there now

 @example
 ```ts
 await stillTheSameProcess({ procRoot: '/proc', member, },); // false once the number belongs to another process
 ```
 */
export async function stillTheSameProcess({
  procRoot,
  member,
}: Readonly<{
  procRoot: string;
  member: HookRunMember;
}>,): Promise<boolean> {
  /**
   That number's `stat` line now, empty when no process holds the number any more.
   */
  const stat = await readTextOrEmpty(join(
    procRoot,
    String(member.pid,),
    'stat',
  ),);
  if (stat === ABSENT) return false;
  return Number(statPartsOf(stat,)
    .fields[START_TICKS_FIELD],) === member.startTicks;
}

//endregion Reading one process

//region Reading a whole run

/**
 What one read of a whole run answered.
 */
export type HookRunMembersRead =
  | Readonly<{
    /**
     The run and every descendant of it alive at this reading, each read once.
     */
    state: 'members';
    members: readonly HookRunMember[];
  }>
    | Readonly<{
      /**
       One process of the run could not be read, so the run is one no progress cannot be told of.
       */
      state: 'unreadable';
      pid: number;
      program: string;
      reason: string;
    }>;

/**
 Reads the set of processes a hook run is: the run's own process and every descendant of it, of every depth, alive at this
 reading.

 A descendant that ended between the process table's read and this one is left out of the set, which is ordinary on a working
 hook (a `sh -c` whose program has finished is waiting for nothing), and a set whose members changed since the previous
 reading is a run that made progress. A process of the set that cannot be read at all makes the whole run one that cannot be
 told, and is never ended.

 @param procRoot - directory of the proc filesystem
 
 @param table - the process table this pass read, which names the descendants
 
 @param run - the run, as its `stat` line reported it

 @returns the set, or that one of its processes could not be read

 @example
 ```ts
 await readHookRunMembers({ procRoot: '/proc', table, run, },); // { state: 'members', members: [{ pid: 4010, startTicks: 918_273, program: 'node', bytes: 336_810, cpuTicks: 2 }] }
 ```
 */
export async function readHookRunMembers({
  procRoot,
  table,
  run,
}: Readonly<{
  procRoot: string;
  table: ProcessTable;
  run: ProcessEntry;
}>,): Promise<HookRunMembersRead> {
  /**
   The run's own process, then every descendant of it.
   */
  const pids = [
    run.pid,
    ...descendantsOf({
      table,
      pid: run.pid,
    },),
  ];
  /**
   What each of them answered, in the same order.
   */
  const reads = await Promise.all(pids.map(function readOne(pid,): Promise<MemberRead> {
    return readMember({
      procRoot,
      pid,
    },);
  },),);
  /**
   The processes of the set, as the reads answered them.
   */
  const members: HookRunMember[] = [];
  for (const index of pids.keys()) {
    /**
     The process the table walked, which is what makes this number a descendant of the run.
     */
    const walked = table.processes
      .get(pids[index] ?? 0,);
    /**
     What this reading answered of it.
     */
    const read = reads[index];
    if (read === undefined) continue;
    if (read.state === 'ended') continue;
    if (read.state === 'unreadable') {
      return {
        state: 'unreadable',
        pid: run.pid,
        program: run.comm,
        reason: `process ${String(read.pid,)}: ${read.reason}`,
      };
    }
    // The table's entry is what says this number was the run's descendant, so a reading that names another start time is
    // another process the kernel gave the number to in between, and nothing of it belongs to the run.
    if (walked?.startTicks
      !== read.member
        .startTicks) {
      return {
        state: 'unreadable',
        pid: run.pid,
        program: run.comm,
        reason: `process ${String(read.member
          .pid,)} started at ${String(read.member
            .startTicks,)} clock ticks, `
          + `not the ${String(walked?.startTicks,)} the process table walked: its number was given to another process`,
      };
    }
    members.push(read.member,);
  }
  return {
    state: 'members',
    members,
  };
}

/**
 Tells whether a run moved anything between two readings: whether any member's counters moved, or whether the set of members is
 not the same set.

 The test the watcher acts on is the negative of this one, and it is an equality of the sets and of their counters, so no
 number of bytes and no rate is typed anywhere.

 @param previous - the set as the last reading named it
 
 @param current - the set as this reading names it

 @returns whether the run made progress

 @example
 ```ts
 movedSince({ previous: [member], current: [{ ...member, bytes: member.bytes + 1 }], },); // true
 ```
 */
export function movedSince({
  previous,
  current,
}: Readonly<{
  previous: readonly HookRunMember[];
  current: readonly HookRunMember[];
}>,): boolean {
  if (previous.length !== current.length) return true;
  /**
   The previous reading's members, by the process number and start time that name one process.
   */
  const previousByKey = new Map<string, HookRunMember>(previous.map(function entryOf(other,): readonly [
    string,
    HookRunMember
  ] {
    return [
      `${String(other.pid,)}:${String(other.startTicks,)}`,
      other,
    ];
  },),);
  for (const member of current) {
    /**
     The same process as the previous reading named it, if it is there at all.
     */
    const before = previousByKey.get(`${String(member.pid,)}:${String(member.startTicks,)}`,);
    if (before === undefined) return true;
    if (before.bytes !== member.bytes) return true;
    if (before.cpuTicks !== member.cpuTicks) return true;
  }
  return false;
}

/**
 Names one member for a line: its process number and the program the kernel holds for it.

 @param member - the process

 @returns text such as `4010 (node)`

 @example
 ```ts
 memberText(member,); // '4010 (node)'
 ```
 */
export function memberText(member: HookRunMember,): string {
  return `${String(member.pid,)} (${member.program})`;
}

/**
 Names the members of a set for one line.

 @param members - the processes

 @returns text such as `4010 (node), 4011 (sh), 4012 (sleep)`

 @example
 ```ts
 membersText([node, sh,],); // '4010 (node), 4011 (sh)'
 ```
 */
export function membersText(members: readonly HookRunMember[],): string {
  return members.map(memberText,)
    .join(', ',);
}

/**
 Tells how long a run stood still, in the watcher's own interval, which is the only clock the test has.

 @param intervals - how many of the watcher's intervals in a row nothing moved
 
 @param intervalMs - milliseconds between two watcher passes

 @returns text such as `2 intervals of 2000 ms`

 @example
 ```ts
 quietText({ intervals: 2, intervalMs: 2_000, },); // '2 intervals of 2000 ms'
 ```
 */
export function quietText({
  intervals,
  intervalMs,
}: Readonly<{
  intervals: number;
  intervalMs: number;
}>,): string {
  return `${String(intervals,)} intervals of ${String(intervalMs,)} ms`;
}

//endregion Reading a whole run
