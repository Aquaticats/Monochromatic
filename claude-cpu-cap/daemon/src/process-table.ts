/**
 One walk of the process table under the watcher's own `/proc` root, in two parts, and the grouping of descendants under each
 Claude Code session process.

 The walk reads only `<procRoot>/<pid>/stat`, `<procRoot>/<pid>/status`, `<procRoot>/<pid>/cgroup` and the target of
 `<procRoot>/<pid>/exe`; no command line and no environment is read, so nothing a pass keeps can hold a credential.

 Two fields of that one `stat` line tell how the kernel started a process: the POSIX session it belongs to and the terminal
 it controls. Claude Code starts a command hook in a session of its own with no controlling terminal, and starts every other
 child of a session in the session's own session, which is what tells a hook run from a standing server without reading a
 command line.

 It is split in two because one `stat` read per process is what the table costs, and everything else is needed only for the
 descendants of a session, which are a handful: measured on this host at 2026-12-03T05:09:32Z, one `stat` read for each of
 1 069 processes took 19.7 ms, while reading all four files for every process took 172.6 ms a pass, 8.6 percent of the 2 s
 interval.

 @module
 */

import {
  readdir,
  readlink,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  ABSENT,
  CLAUDE_PROGRAM_NAME,
  CLOCK_TICKS_PER_SECOND,
  KIB_PER_MIB,
} from './constants.ts';
import {
  firstFieldOf,
  isAllDigits,
  readTextOrEmpty,
  textAfterLinePrefix,
} from './files.ts';

//region Types

/**
 One process of the table a pass read: what `<procRoot>/<pid>/stat` holds, and nothing more.
 */
export type ProcessEntry = Readonly<{
  /**
   Process id.
   */
  pid: number;
  /**
   Process id of the parent.
   */
  parentPid: number;
  /**
   Program name the kernel holds for the process (`comm`, at most 15 characters).
   */
  comm: string;
  /**
   Start time in clock ticks since boot; with the pid it tells one process from a later one that reuses the pid.
   */
  startTicks: number;
  /**
   The POSIX session the process belongs to: its `stat` field 6. It equals the process's own id when the process leads a
   session of its own, which is how Claude Code starts a command hook, and it is the id of the session process otherwise.
   */
  sessionPid: number;
  /**
   Number of the controlling terminal the process has, its `stat` field 7; {@link NO_CONTROLLING_TERMINAL} for a process
   that has none, which a command hook never does.
   */
  controllingTerminal: number;
}>;

/**
 What a pass reads of one process only when it belongs to a session: its memory, its cgroup and its executable.
 */
export type ProcessDetails = Readonly<{
  /**
   Resident memory in KiB, as `<procRoot>/<pid>/status` reports `VmRSS`.
   */
  residentKb: number;
  /**
   The path on the `0::` line of `<procRoot>/<pid>/cgroup`, empty when that line could not be read. The whole path, not its
   last component, because the cgroup a session's commands run in is told by a path component, and a nested cgroup below it
   still belongs to it.
   */
  cgroupPath: string;
  /**
   Base name of the executable `<procRoot>/<pid>/exe` links to, empty when the link could not be read.
   */
  program: string;
}>;

/**
 Every process one pass read, the children of each, and the uptime their start ticks are counted from.
 */
export type ProcessTable = Readonly<{
  /**
   Processes by process id.
   */
  processes: ReadonlyMap<number, ProcessEntry>;
  /**
   Child process ids by parent process id.
   */
  childrenOf: ReadonlyMap<number, readonly number[]>;
  /**
   Seconds since boot, as `<procRoot>/uptime` reports it.
   */
  uptimeSeconds: number;
}>;

//endregion Types

//region Failures a walk expects

/**
 Reports a process that ended while the table was being read, which the walk skips.

 A process ending between the listing of the proc root and the read of its `stat` is ordinary on a busy host, so it travels as
 this error and the walk carries on.
 */
export class ProcessEndedError extends Error {
  /**
   Stable error classification independent of minification.
   */
  override readonly name = 'ProcessEndedError';

  /**
   Creates the error for one process id.

   @param pid - process id whose `stat` was gone
   */
  constructor(pid: number,) {
    super(`process ${String(pid,)} ended while the process table was read`,);
  }
}

/**
 Reports a `stat` line whose program name cannot be found, which a kernel never writes.

 The name sits between a `(` and a `)`, so a line without both means this walk read something other than a `stat` line.
 */
export class StatLineWithoutNameError extends Error {
  /**
   Stable error classification independent of minification.
   */
  override readonly name = 'StatLineWithoutNameError';

  /**
   Creates the error for one file.

   @param file - the file whose line had no program name
   */
  constructor(file: string,) {
    super(`${file} holds no process name between parentheses`,);
  }
}

//endregion Failures a walk expects

//region Reading one process

/**
 Tells whether a readlink failure is the expected one: the process ended, or it belongs to another account.

 @param error - caught value

 @returns true for `ENOENT` and `EACCES`

 @example
 ```ts
 isUnreadableLink(Object.assign(new Error('x'), { code: 'EACCES', },),); // true
 ```
 */
export function isUnreadableLink(error: unknown,): boolean {
  return (Error.isError(error,)) && ('code' in error)
    && ((error.code === 'ENOENT') || (error.code === 'EACCES'));
}

/**
 Reads the target of a process's `exe` link, answering an empty string when it cannot be read.

 @param link - `<procRoot>/<pid>/exe`

 @returns the target, or {@link ABSENT} when the process ended or belongs to another account

 @throws Error on any failure other than those two

 @example
 ```ts
 await readLinkOrAbsent('/proc/1/exe',); // '/usr/lib/systemd/systemd' on this host
 ```
 */
export async function readLinkOrAbsent(link: string,): Promise<string> {
  try {
    return await readlink(link,);
  } catch (error) {
    if (isUnreadableLink(error,)) return ABSENT;
    throw error;
  }
}

/**
 Splits one `stat` line into the program name and the fields after it.

 The name sits between the first `(` and the last `)`, because it may itself hold either character.

 @param text - contents of `<procRoot>/<pid>/stat`

 @returns the program name and the fields after it, the state first

 @throws StatLineWithoutNameError when the line has no name between parentheses

 @example
 ```ts
 statPartsOf('4242 (claude) S 1 4242 4242 0 -1 4194560 1 0 0 0 0 0 0 0 20 0 12 0 900 100 0'); // ['claude', ['S', '1', ...]]
 ```
 */
export function statPartsOf(text: string,): Readonly<{
  comm: string;
  fields: readonly string[]
}> {
  /**
   Position of the closing parenthesis of the program name.
   */
  const close = text.lastIndexOf(')',);
  /**
   Position of its opening parenthesis.
   */
  const open = text.indexOf('(',);
  if ((close === NOT_FOUND) || (open === NOT_FOUND)
    || (close < open)) {
    throw new StatLineWithoutNameError('the stat line read',);
  }
  return {
    comm: text.slice(
      open + 1,
      close,
    ),
    fields: text.slice(close + 1,)
      .trim()
      .split(' ',),
  };
}

/**
 What `String#lastIndexOf` and `String#indexOf` answer when the text is not there; the linter asks for the comparison
 spelled this way, and naming it says what the number means at both sites.
 */
const NOT_FOUND = -1;

/**
 Index of the parent process id in the fields {@link statPartsOf} returns: `stat` field 4, after state at index 0.
 */
const PARENT_PID_FIELD = 1;

/**
 Index of the start time in the fields {@link statPartsOf} returns: `stat` field 22.
 */
const START_TICKS_FIELD = 19;

/**
 Index of the POSIX session in the fields {@link statPartsOf} returns: `stat` field 6.
 */
const SESSION_FIELD = 3;

/**
 Index of the controlling terminal in the fields {@link statPartsOf} returns: `stat` field 7.
 */
const CONTROLLING_TERMINAL_FIELD = 4;

/**
 Reads one process's `stat` line, the one read a pass makes for every process.

 @param procRoot - directory of the proc filesystem, `/proc` on a live host

 @param pid - process id to read

 @returns the process

 @throws ProcessEndedError when its `stat` is gone, which is a process that ended while the table was read

 @example
 ```ts
 await readProcess({ procRoot: '/proc', pid: 4242, },);
 ```
 */
export async function readProcess({
  procRoot,
  pid,
}: Readonly<{
  procRoot: string;
  pid: number;
}>,): Promise<ProcessEntry> {
  /**
   Path of this process's `stat` file.
   */
  const statPath = join(
    procRoot,
    String(pid,),
    'stat',
  );
  /**
   That file's line, empty when the process ended while the table was read.
   */
  const stat = await readTextOrEmpty(statPath,);
  if (stat === ABSENT) throw new ProcessEndedError(pid,);
  /**
   The name and fields of that line.
   */
  const parts = statPartsOf(stat,);
  return {
    pid,
    parentPid: Number(parts.fields[PARENT_PID_FIELD],),
    comm: parts.comm,
    startTicks: Number(parts.fields[START_TICKS_FIELD],),
    sessionPid: Number(parts.fields[SESSION_FIELD],),
    controllingTerminal: Number(parts.fields[CONTROLLING_TERMINAL_FIELD],),
  };
}

/**
 Reads one process, answering an empty list when it ended while the table was being read.

 An empty list rather than nothing keeps absence out of a union: this repository models a value that may not be there without
 `undefined` in a type, and a process that ended is exactly the case the walk skips.

 @param procRoot - directory of the proc filesystem, `/proc` on a live host

 @param pid - process id to read

 @returns the process alone, or no entries when it ended meanwhile

 @throws Error on any failure other than the process having ended

 @example
 ```ts
 await readProcessOrNothing({ procRoot: '/proc', pid: 4242, },);
 ```
 */
export async function readProcessOrNothing({
  procRoot,
  pid,
}: Readonly<{
  procRoot: string;
  pid: number;
}>,): Promise<readonly ProcessEntry[]> {
  try {
    return [await readProcess({
      procRoot,
      pid,
    },),];
  } catch (error) {
    // A process that ended between the listing and its read is ordinary; anything else is this walk's defect.
    if (!(error instanceof ProcessEndedError)) throw error;
    return [];
  }
}

/**
 Reads one process's memory, cgroup and executable, which a pass reads only for the processes of a session.

 @param procRoot - directory of the proc filesystem, `/proc` on a live host

 @param pid - process id to read

 @returns the details, with an empty cgroup path and executable when those could not be read

 @example
 ```ts
 await readDetails({ procRoot: '/proc', pid: 4242, },);
 ```
 */
export async function readDetails({
  procRoot,
  pid,
}: Readonly<{
  procRoot: string;
  pid: number;
}>,): Promise<ProcessDetails> {
  /**
   Directory of that process in the proc tree.
   */
  const dir = join(
    procRoot,
    String(pid,),
  );
  /**
   The process's status, which holds its resident memory; empty when it ended meanwhile.
   */
  const status = await readTextOrEmpty(join(
    dir,
    'status',
  ),);
  /**
   The `VmRSS` field's first number, in kB, `NaN` when the field is absent.
   */
  const residentKb = Number(
    firstFieldOf(textAfterLinePrefix({
      text: status,
      prefix: 'VmRSS:',
    },),),
  );
  /**
   The process's `cgroup` file, which names the cgroup path it runs in.
   */
  const cgroup = await readTextOrEmpty(join(
    dir,
    'cgroup',
  ),);
  /**
   The target of the process's executable link, empty when it cannot be read.
   */
  const executable = await readLinkOrAbsent(join(
    dir,
    'exe',
  ),);
  return {
    residentKb: Number.isNaN(residentKb,) ? 0 : residentKb,
    cgroupPath: textAfterLinePrefix({
      text: cgroup,
      prefix: '0::',
    },),
    program: executable.split('/',)
      .pop()
      ?? ABSENT,
  };
}

//endregion Reading one process

//region Reading the table

/**
 Walks every process under a proc root, reading one file each, and groups each parent's children.

 @param procRoot - directory of the proc filesystem, `/proc` on a live host

 @returns the processes, their children and the uptime their start ticks count from

 @example
 ```ts
 const table = await readProcessTable({ procRoot: '/proc', },);
 table.processes.size; // about 1 100 on this host
 ```
 */
export async function readProcessTable({ procRoot, }: Readonly<{
  procRoot: string;
}>,): Promise<ProcessTable> {
  /**
   Contents of the uptime file; a fixture without one counts start ticks from 0.
   */
  const uptime = await readTextOrEmpty(join(
    procRoot,
    'uptime',
  ),);
  /**
   Entries of the proc root.
   */
  const names = await readdir(procRoot,);
  /**
   Process ids those entries name.
   */
  const pids = names.filter(function isDigits(name,): boolean {
    return isAllDigits(name,);
  },)
    .map(Number,);
  /**
   The processes every read answered; a process that ended while the table was read answers nothing and is left out.
   */
  const read = (await Promise.all(pids.map(function readOne(pid,): Promise<readonly ProcessEntry[]> {
    return readProcessOrNothing({
      procRoot,
      pid,
    },);
  },),)).flat();
  /**
   Every process that could be read, by process id.
   */
  const processes = new Map<number, ProcessEntry>();
  /**
   Children of each parent, by parent process id.
   */
  const childrenOf = new Map<number, number[]>();
  for (const entry of read) {
    if (entry === undefined) continue;
    processes.set(
      entry.pid,
      entry,
    );
    /**
     The children already listed for this parent.
     */
    const siblings = childrenOf.get(entry.parentPid,);
    if (siblings === undefined) childrenOf.set(
      entry.parentPid,
      [entry.pid,],
    );
    else siblings.push(entry.pid,);
  }
  return {
    processes,
    childrenOf,
    uptimeSeconds: Number(
      firstFieldOf(uptime,),
    ),
  };
}

/**
 Reads the memory, cgroup and executable of some processes, which a pass asks for the processes of a session only.

 @param procRoot - directory of the proc filesystem, `/proc` on a live host

 @param pids - the processes to read, each once

 @returns the details by process id

 @example
 ```ts
 const details = await readProcessDetails({ procRoot: '/proc', pids: [4243, 4244,], },);
 details.get(4243,); // { residentKb: 51200, cgroupPath: '/user.slice/.../claude-code-bash', program: 'bash' }
 ```
 */
export async function readProcessDetails({
  procRoot,
  pids,
}: Readonly<{
  procRoot: string;
  pids: readonly number[];
}>,): Promise<ReadonlyMap<number, ProcessDetails>> {
  /**
   The distinct processes to read.
   */
  const distinct = [...new Set(pids,),];
  /**
   What each of them answered.
   */
  const read = await Promise.all(distinct.map(function readOne(pid,): Promise<ProcessDetails> {
    return readDetails({
      procRoot,
      pid,
    },);
  },),);
  return new Map(distinct.map(function byPid(
    pid,
    index,
  ): readonly [
    number,
    ProcessDetails
  ] {
    /**
     The details of that process, which is the one this index asked for.
     */
    const detail = read[index];
    if (detail === undefined) throw new Error(`no details were read for process ${String(pid,)}`,);
    return [
      pid,
      detail,
    ];
  },),);
}

/**
 Tells whether one process is a Claude Code session.

 `comm` alone is what this host sets: every session's `comm` is `claude` (measured 2026-12-02T23:44:57-05:00 over four
 sessions, and again at 23:08 for a fifth that started meanwhile). A session that runs under another name, as a wrapper
 script's process would, is not seen, which is a known limit of this watch.

 @param entry - one process of the table

 @returns whether the process is a Claude Code session

 @example
 ```ts
 isClaudeSession({ pid: 4242, parentPid: 1, comm: 'claude', startTicks: 918_273, },); // true
 ```
 */
export function isClaudeSession(entry: ProcessEntry,): boolean {
  return entry.comm === CLAUDE_PROGRAM_NAME;
}

/**
 Collects every descendant of one process, of every depth.

 @param table - the process table

 @param pid - ancestor to walk from

 @returns the descendant process ids, in no particular order

 @example
 ```ts
 descendantsOf({ table, pid: 4242, },); // [4243, 4244, 4251]
 ```
 */
export function descendantsOf({
  table,
  pid,
}: Readonly<{
  table: ProcessTable;
  pid: number;
}>,): readonly number[] {
  /**
   Descendants collected so far.
   */
  const descendants: number[] = [];
  /**
   Processes whose own children are still to be visited.
   */
  const pending = [...(table.childrenOf
    .get(pid,)
    ?? []),];
  while (pending.length > 0) {
    /**
     Next descendant to visit.
     */
    const next = pending.pop();
    if (next === undefined) break;
    descendants.push(next,);
    for (const child of table.childrenOf
      .get(next,)
      ?? []) pending.push(child,);
  }
  return descendants;
}

/**
 Tells how long a process has lived, from the table's uptime and its start ticks.

 @param table - the process table the entry came from

 @param entry - one process of the table

 @returns age in seconds, negative when the proc root's uptime is older than the process's start

 @example
 ```ts
 ageSecondsOf({ table, entry, },); // 3 285.4
 ```
 */
export function ageSecondsOf({
  table,
  entry,
}: Readonly<{
  table: ProcessTable;
  entry: ProcessEntry;
}>,): number {
  return table.uptimeSeconds - (entry.startTicks
    / CLOCK_TICKS_PER_SECOND);
}

/**
 Turns resident memory in KiB into MiB.

 @param residentKb - resident memory in KiB

 @returns the same quantity in MiB

 @example
 ```ts
 mibOf(1_048_576,); // 1024
 ```
 */
export function mibOf(residentKb: number,): number {
  return residentKb / KIB_PER_MIB;
}

//endregion Reading the table
