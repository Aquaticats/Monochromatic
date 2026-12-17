// Finds Pants daemons that have no client connected and no child process, and ends them after ten idle minutes.
// Pants 2.33.2 has no idle exit: its daemon ends only when its pidfile changes, its memory bound passes, or it is
// killed. The pilot measured about 140 to 160 MiB PSS per idle daemon and 33 CPU-seconds per idle hour extending
// leases (doc/decision/pants-takes-over-the-tasks-and-agents-use-task-run-until-then.md, "The move begins"), and
// twenty idle checkouts
// would hold about 3.1 GiB PSS until the machine restarts. The idle minutes are recorded in the watcher's state and
// the watcher's own ending sends the signal, so a daemon that is running a task is never ended.
//
// @module pantsd-idle-stop

import {
  readFile,
  readdir,
  readlink,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  type Logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';
import {
  ABSENT,
  MS_PER_SECOND,
} from './constants.ts';
import { isAllDigits, } from './files.ts';
import { stillTheSameProcess, } from './hook-run-counters.ts';
import {
  descendantsOf,
  isUnreadableLink,
  type ProcessEntry,
  type ProcessTable,
} from './process-table.ts';
import type {
  HookRunEnding,
  PantsdIdleState,
  SignalDelivery,
} from './types.ts';

/**
 Process-name prefix the kernel gives a Pants daemon: `pantsd [<buildroot>]`, cut at the kernel's fifteen-character
 comm limit, which leaves this prefix for every checkout path.
 */
export const PANTSD_PROGRAM_PREFIX = 'pantsd [';

/**
 Minutes a daemon is seen idle before this watch ends it: ten minutes, so consecutive agent steps reuse a warm daemon
 while a checkout left open does not hold its memory for the whole session.
 */
const PANTSD_IDLE_MINUTES: number = 10;

/**
 Seconds in one minute, to turn the idle minutes into the milliseconds the watcher's clock counts.
 */
const SECONDS_PER_MINUTE: number = 60;

/**
 How long a daemon is seen idle before this watch ends it, in seconds.
 */
const PANTSD_IDLE_SECONDS: number = PANTSD_IDLE_MINUTES * SECONDS_PER_MINUTE;

/**
 How long a daemon is seen idle before this watch ends it, in milliseconds.
 */
export const PANTSD_IDLE_MS: number = PANTSD_IDLE_SECONDS * MS_PER_SECOND;

/**
 Column of the TCP state in one `/proc/<pid>/net/tcp` row.
 */
const TCP_STATE_FIELD: number = 3;

/**
 Column of the socket inode in one `/proc/<pid>/net/tcp` row.
 */
const TCP_INODE_FIELD: number = 9;

/**
 Field count a data row of the kernel's TCP table holds at least.
 */
const TCP_MINIMUM_FIELDS: number = 10;

/**
 One TCP socket row read from a process's `/proc/<pid>/net/tcp` table.
 */
export type TcpSocketRow = Readonly<{
  /**
   Socket inode the kernel's table names.
   */
  inode: number;
  /**
   Two-character TCP state from the kernel's table (`01` established, `0A` listening).
   */
  state: string;
}>;

/**
 What reading one process's TCP tables answered: its rows, or that neither table could be read.
 */
export type TcpTables =
  | Readonly<{
    /**
     The kernel's TCP tables were read.
     */
    state: 'read';
    /**
     The rows those tables held.
     */
    rows: readonly TcpSocketRow[];
  }>
    | Readonly<{
      /**
       Neither TCP table could be read, so the daemon is judged busy rather than ended on a guess.
       */
      state: 'unreadable';
    }>;

/**
 Splits one TCP table's text into its socket inode and state rows, skipping the header and rows without an inode.

 @param text - contents of `/proc/<pid>/net/tcp` or `tcp6`

 @returns one row per data row with a numeric inode

 @example
 ```ts
 parseTcpTable({ text: 'sl local rem st ... inode\n0: 0100007F:A093 0 0A ... 1001 1\n', }); // [{ inode: 1001, state: '0A' }]
 ```
 */
export function parseTcpTable({ text, }: Readonly<{ text: string; }>,): readonly TcpSocketRow[] {
  /**
   Data rows that named a socket inode.
   */
  const rows: TcpSocketRow[] = [];
  for (const line of text.split('\n',)) {
    /**
     Whitespace-separated fields of that line.
     */
    const fields = line.trim()
      .split(' ',)
      .filter(function isNotEmpty(field,): boolean {
        return field !== '';
      },);
    if (fields.length < TCP_MINIMUM_FIELDS) continue;
    /**
     State column of the row.
     */
    const state = fields.at(TCP_STATE_FIELD,);
    /**
     Inode column of the row.
     */
    const inodeText = fields.at(TCP_INODE_FIELD,);
    if ((state === undefined) || (inodeText === undefined)) continue;
    if (!isAllDigits(inodeText,)) continue;
    /**
     Parsed inode number.
     */
    const inode = Number(inodeText,);
    if (!Number.isFinite(inode,)) continue;
    rows.push({
      inode,
      state,
    },);
  }
  return rows;
}

/**
 Reads one text file, answering {@link ABSENT} when it is missing or belongs to another account.

 @param file - path to read

 @returns the file text, or {@link ABSENT}

 @example
 ```ts
 await readTextOrAbsent({ file: '/proc/1/net/tcp6', }); // '' on a host without an IPv6 table
 ```
 */
async function readTextOrAbsent({ file, }: Readonly<{ file: string; }>,): Promise<string> {
  try {
    return await readFile(
      file,
      'utf8',
    );
  } catch (error) {
    if (isUnreadableLink(error,)) return ABSENT;
    throw error;
  }
}

/**
 Reads one directory, answering an empty list when it is missing or belongs to another account.

 @param dir - directory to list

 @returns its entry names, or an empty list

 @example
 ```ts
 await readDirectoryOrEmpty({ dir: '/proc/1/fd', }); // ['0', '1', ...]
 ```
 */
async function readDirectoryOrEmpty({ dir, }: Readonly<{ dir: string; }>,): Promise<readonly string[]> {
  try {
    return await readdir(dir,);
  } catch (error) {
    if (isUnreadableLink(error,)) return [];
    throw error;
  }
}

/**
 Reads the TCP tables of one process's network namespace, `tcp` and `tcp6`.

 @param procRoot - proc filesystem root

 @param pid - process whose namespace tables to read

 @returns the rows of whichever tables could be read, or unreadable when neither could be

 @example
 ```ts
 await tcpRowsOf({ procRoot: '/proc', pid: 33, }); // { state: 'read', rows: [{ inode: 844246773, state: '0A' }] }
 ```
 */
export async function tcpRowsOf({
  procRoot,
  pid,
}: Readonly<{
  procRoot: string;
  pid: number;
}>): Promise<TcpTables> {
  /**
   Directory of the process's network namespace tables.
   */
  const base = join(
    procRoot,
    String(pid,),
    'net',
  );
  /**
   Table texts that could be read, each tagged with its name.
   */
  const texts = await Promise.all(
    [
      'tcp',
      'tcp6',
    ].map(async function readOne(name,): Promise<string> {
      return await readTextOrAbsent({ file: join(
        base,
        name,
      ), },);
    },),
  );
  /**
   Texts that were actually read, not absent.
   */
  const present = texts.filter(function isPresent(text,): boolean {
    return text !== ABSENT;
  },);
  if (present.length === 0) return { state: 'unreadable', };
  /**
   Rows of every table that was read.
   */
  const rows: TcpSocketRow[] = [];
  for (const text of present) rows.push(...parseTcpTable({ text, },),);
  return {
    state: 'read',
    rows,
  };
}

/**
 Reads the socket inodes a process holds from its descriptor links, leaving out non-socket descriptors.

 @param procRoot - proc filesystem root

 @param pid - process whose descriptor links to read

 @returns socket inode numbers; empty when the process ended or no socket could be read

 @example
 ```ts
 await socketInodesOf({ procRoot: '/proc', pid: 33, }); // [844246773, 844246774]
 ```
 */
export async function socketInodesOf({
  procRoot,
  pid,
}: Readonly<{
  procRoot: string;
  pid: number;
}>): Promise<readonly number[]> {
  /**
   Descriptor entry names of that process.
   */
  const entries = await readDirectoryOrEmpty({ dir: join(
    procRoot,
    String(pid,),
    'fd',
  ), },);
  /**
   Links of those descriptors that could be read, as their `socket:[inode]` targets or other targets.
   */
  const links = await Promise.all(entries.map(async function readOne(entry,): Promise<string> {
    try {
      return await readlink(join(
        procRoot,
        String(pid,),
        'fd',
        entry,
      ),);
    } catch (error) {
      if (isUnreadableLink(error,)) return ABSENT;
      throw error;
    }
  },),);
  /**
   Socket inode numbers found among the links.
   */
  const inodes: number[] = [];
  for (const target of links) {
    if ((!target.startsWith('socket:[',)) || (!target.endsWith(']',))) continue;
    /**
     Inode digits between the brackets.
     */
    const inodeText = target.slice(
      'socket:['.length,
      -1,
    );
    if (!isAllDigits(inodeText,)) continue;
    /**
     Parsed inode number.
     */
    const inode = Number(inodeText,);
    if (Number.isFinite(inode,)) inodes.push(inode,);
  }
  return inodes;
}

/**
 Tells whether one Pants daemon is busy: a descendant process is alive, a socket it holds is connected, or its socket
 state could not be read.

 @param table - process table of this pass

 @param entry - the daemon's process entry

 @param procRoot - proc filesystem root

 @returns true when the daemon must be left alone this pass

 @example
 ```ts
 await pantsdIsBusy({ table, entry, procRoot: '/proc', }); // false for an idle daemon whose only socket listens
 ```
 */
export async function pantsdIsBusy({
  table,
  entry,
  procRoot,
}: Readonly<{
  table: ProcessTable;
  entry: ProcessEntry;
  procRoot: string;
}>): Promise<boolean> {
  /**
   Descendants of the daemon alive in this pass's process table.
   */
  const descendants = descendantsOf({
    table,
    pid: entry.pid,
  },);
  if (descendants.length > 0) return true;
  /**
   Socket inodes held by the daemon.
   */
  const inodes = await socketInodesOf({
    procRoot,
    pid: entry.pid,
  },);
  if (inodes.length === 0) return true;
  /**
   TCP rows the kernel lists for the daemon's namespace.
   */
  const tables = await tcpRowsOf({
    procRoot,
    pid: entry.pid,
  },);
  if (tables.state === 'unreadable') return true;
  for (const row of tables.rows) {
    if ((row.state !== '0A') && inodes.includes(row.inode,)) return true;
  }
  return false;
}

/**
 Reads the build root a Pants daemon runs in, answering empty when its working directory cannot be read.

 @param procRoot - proc filesystem root

 @param pid - daemon process id

 @returns working directory target, or empty when unreadable

 @example
 ```ts
 await readCheckout({ procRoot: '/proc', pid: 33, }); // '/home/user/Monochromatic'
 ```
 */
async function readCheckout({
  procRoot,
  pid,
}: Readonly<{
  procRoot: string;
  pid: number;
}>): Promise<string> {
  try {
    return await readlink(join(
      procRoot,
      String(pid,),
      'cwd',
    ),);
  } catch (error) {
    if (isUnreadableLink(error,)) return '';
    throw error;
  }
}

/**
 One idle-stop watch pass over a process table: records when each idle daemon was first seen, and ends those idle for
 at least {@link PANTSD_IDLE_MS}.

 @param table - process table of this pass

 @param procRoot - proc filesystem root

 @param state - idle-since map from the previous pass

 @param now - current time in milliseconds

 @param ending - signal boundary and mode the pass shares with the hook-run watch

 @param l - logger of the watch

 @returns idle-since map for the next pass, holding no daemon that was busy or ended

 @example
 ```ts
 state.pantsdIdle = await stopIdlePantsDaemons({ table, procRoot: '/proc', state: state.pantsdIdle, now, ending, l, });
 ```
 */
export async function stopIdlePantsDaemons({
  table,
  procRoot,
  state,
  now,
  ending,
  l,
}: Readonly<{
  table: ProcessTable;
  procRoot: string;
  state: PantsdIdleState;
  now: number;
  ending: HookRunEnding;
  l: Logger;
}>): Promise<PantsdIdleState> {
  /**
   Logger tagged with this function.
   */
  const il = tagged({
    tag: stopIdlePantsDaemons.name,
    l,
  },);
  /**
   Processes of this table that are Pants daemons.
   */
  const pantsdProcesses = [
    ...table.processes
      .values(),
  ]
    .filter(function isPantsd(entry,): boolean {
      return entry.comm
        .startsWith(PANTSD_PROGRAM_PREFIX,);
    },);
  /**
   Daemons of this table, in process id order.
   */
  const daemons = pantsdProcesses.toSorted(function byPid(
    left,
    right,
  ): number {
    return left.pid - right.pid;
  },);
  return await daemons.reduce(
    async function nextState(
      previous: Promise<Record<string, number>>,
      entry: ProcessEntry,
    ): Promise<Record<string, number>> {
    /**
     Recorded idle times so far, to copy this daemon's answer into.
     */
      const next = await previous;
    /**
     Identity key of this process, so a later process with the same number is another daemon.
     */
      const key = `${String(entry.pid,)}:${String(entry.startTicks,)}`;
    /**
     Whether the daemon was busy or could not be judged this pass.
     */
      const busy = await pantsdIsBusy({
        table,
        entry,
        procRoot,
      },);
      if (busy) return next;
    /**
     Time this daemon was first seen idle, or now when first seen.
     */
      const idleSince = state[key] ?? now;
      if ((now - idleSince) < PANTSD_IDLE_MS) {
        next[key] = idleSince;
        return next;
      }
    /**
     Checkout the daemon reported as its build root, or empty when its working directory could not be read.
     */
      const checkout = await readCheckout({
        procRoot,
        pid: entry.pid,
      },);
    /**
     Whether the same process still holds the number just before the signal.
     */
      const sameProcess = await stillTheSameProcess({
        procRoot,
        member: {
          pid: entry.pid,
          startTicks: entry.startTicks,
          program: entry.comm,
          bytes: 0,
          cpuTicks: 0,
        },
      },);
      if (!sameProcess) return next;
    /**
     What the kernel did with the end signal.
     */
      const delivery: SignalDelivery = ending.send({
        pid: entry.pid,
        signal: 'SIGTERM',
      },);
      if (delivery.state === 'sent') {
        il.info(
          `PANTSD-IDLE-STOPPED pid=${String(entry.pid,)} checkout=${checkout || 'unknown'} idle_ms=${String(now - idleSince,)}`,
        );
      } else if (delivery.state === 'refused') {
        il.warn(
          `PANTSD-IDLE-SIGNAL-REFUSED pid=${String(entry.pid,)} checkout=${checkout || 'unknown'}: ${delivery.reason}`,
        );
      }
      return next;
    },
    Promise.resolve<Record<string, number>>({},),
  );
}
