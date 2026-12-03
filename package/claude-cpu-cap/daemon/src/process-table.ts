/**
 One walk of the process table under the watcher's own `/proc` root, and the grouping of descendants under each Claude Code
 session process.

 The walk reads only `<procRoot>/<pid>/stat`, `<procRoot>/<pid>/status`, `<procRoot>/<pid>/cgroup` and the target of
 `<procRoot>/<pid>/exe`; no command line and no environment is read, so nothing a pass keeps can hold a credential.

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
  isMissingFile,
  readTextOrEmpty,
} from './files.ts';

//region Types

/**
 One process of the table a pass read.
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
   Resident memory in KiB, as `<procRoot>/<pid>/status` reports `VmRSS`.
   */
  residentKb: number;
  /**
   Last component of the `0::` line of `<procRoot>/<pid>/cgroup`, empty when that line could not be read.
   */
  cgroupLeaf: string;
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

 @throws on any failure other than those two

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

 @returns the program name and the fields after it, `undefined` when the line has no name

 @example
 ```ts
 statPartsOf('4242 (claude) S 1 4242 4242 0 -1 4194560 1 0 0 0 0 0 0 0 20 0 12 0 900 100 0'); // ['claude', ['S', '1', ...]]
 ```
 */
export function statPartsOf(text: string,): Readonly<{
  comm: string;
  fields: readonly string[]
}> | undefined {
  /**
   Position of the closing parenthesis of the program name.
   */
  const close = text.lastIndexOf(')',);
  /**
   Position of its opening parenthesis.
   */
  const open = text.indexOf('(',);
  if ((close < 0) || (open < 0) || (close < open)) return undefined;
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
 Index of the parent process id in the fields {@link statPartsOf} returns: `stat` field 4, after state at index 0.
 */
const PARENT_PID_FIELD = 1;

/**
 Index of the start time in the fields {@link statPartsOf} returns: `stat` field 22.
 */
const START_TICKS_FIELD = 19;

/**
 Reads one process, answering `undefined` when it ended or could not be read.

 @param procRoot - directory of the proc filesystem, `/proc` on a live host

 @param pid - process id to read

 @returns the process, or `undefined` when its `stat` is gone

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
}>,): Promise<ProcessEntry | undefined> {
  /**
   The process's `stat` line, empty when the process ended while the table was read.
   */
  const stat = await readTextOrEmpty(join(
    procRoot,
    String(pid,),
    'stat',
  ),);
  if (stat === ABSENT) return undefined;
  /**
   The name and fields of that line.
   */
  const parts = statPartsOf(stat,);
  if (parts === undefined) return undefined;
  /**
   The process's status, which holds its resident memory; empty when it ended meanwhile.
   */
  const status = await readTextOrEmpty(join(
    procRoot,
    String(pid,),
    'status',
  ),);
  /**
   The matched `VmRSS` line, which a process of another account may lack.
   */
  const resident = /^VmRSS:\s+(\d+) kB$/m.exec(status,);
  /**
   The process's `cgroup` file, which names the cgroup leaf it runs in.
   */
  const cgroup = await readTextOrEmpty(join(
    procRoot,
    String(pid,),
    'cgroup',
  ),);
  /**
   The matched `0::` line of that file.
   */
  const unified = /^0::(.*)$/m.exec(cgroup,);
  return {
    pid,
    parentPid: Number(parts.fields[PARENT_PID_FIELD],),
    comm: parts.comm,
    startTicks: Number(parts.fields[START_TICKS_FIELD],),
    residentKb: resident === null ? 0 : Number(resident[1],),
    cgroupLeaf: unified === null ? ABSENT : (unified[1] ?? ABSENT).split('/',)
      .pop() ?? ABSENT,
    program: (await readLinkOrAbsent(join(
      procRoot,
      String(pid,),
      'exe',
    ),)).split('/',)
      .pop() ?? ABSENT,
  };
}

//endregion Reading one process

//region Reading the table

/**
 Walks every process under a proc root and groups each parent's children.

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
   Process ids under the proc root.
   */
  const names = await readdir(procRoot,);
  /**
   Every process that could be read, by process id.
   */
  const processes = new Map<number, ProcessEntry>();
  /**
   Children of each parent, by parent process id.
   */
  const childrenOf = new Map<number, number[]>();
  for (const name of names) {
    if (!/^\d+$/.test(name,)) continue;
    /**
     Process id the directory is named after.
     */
    const pid = Number(name,);
    /**
     The process, `undefined` when it ended between the listing and the read.
     */
    const entry = await readProcess({
      procRoot,
      pid,
    },);
    if (entry === undefined) continue;
    processes.set(
      pid,
      entry,
    );
    /**
     The children already listed for this parent.
     */
    const siblings = childrenOf.get(entry.parentPid,);
    if (siblings === undefined) childrenOf.set(
      entry.parentPid,
      [pid,],
    );
    else siblings.push(pid,);
  }
  return {
    processes,
    childrenOf,
    uptimeSeconds: Number(uptime.split(' ',)[0],),
  };
}

/**
 Tells whether one process is a Claude Code session: the kernel holds `claude` as its program name, or its executable is
 one, whichever this host set.

 `comm` alone is enough on this host, where every session's `comm` is `claude`; the executable is checked as well because
 `comm` is a container's own choice (`docker exec ... node claude`) and a session that runs under an interpreter's name
 would otherwise be invisible.

 @param entry - one process of the table

 @returns whether the process is a Claude Code session

 @example
 ```ts
 isClaudeSession({ comm: 'claude', program: 'claude', ...rest, },); // true
 ```
 */
export function isClaudeSession(entry: ProcessEntry,): boolean {
  return (entry.comm === CLAUDE_PROGRAM_NAME) || (entry.program === CLAUDE_PROGRAM_NAME);
}

/**
 Collects every descendant of one process, of every depth.

 @param table - the process table

 @param pid - ancestor to walk from

 @returns the descendant process ids, in no particular order

 @example
 ```ts
 descendantsOf(table, 4242,); // [4243, 4244, 4251]
 ```
 */
export function descendantsOf(table: ProcessTable, pid: number,): readonly number[] {
  /**
   Descendants collected so far.
   */
  const descendants: number[] = [];
  /**
   Processes whose own children are still to be visited.
   */
  const pending = [...(table.childrenOf.get(pid,) ?? []),];
  while (pending.length > 0) {
    /**
     Next descendant to visit.
     */
    const next = pending.pop();
    if (next === undefined) break;
    descendants.push(next,);
    for (const child of table.childrenOf.get(next,) ?? []) pending.push(child,);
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
 ageSecondsOf(table, entry,); // 3 285.4
 ```
 */
export function ageSecondsOf(table: ProcessTable, entry: ProcessEntry,): number {
  return table.uptimeSeconds - entry.startTicks / CLOCK_TICKS_PER_SECOND;
}

/**
 Turns resident memory in KiB into whole MiB.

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
