/**
 The parts of a fixture host whose process table a test decides: the processes its `/proc` holds, the uptime their start ticks
 count from, the memory the host reports, and the channel a pass tells a desktop through.

 @module
 */

import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import type { NotificationChannel, } from '@monochromatic-dev/desktop-notification-core/ts';
import {
  NO_CONTROLLING_TERMINAL,
  statPartsOf,
  type HookRunEnding,
  type HookRunEndingMode,
  type NotifyDesktop,
  type SignalDelivery,
} from '../dist/final/node/index.mjs';

/**
 Index of `utime` in the fields {@link statPartsOf} returns: `stat` field 14.
 */
const UTIME_FIELD = 11;

/**
 Index of `stime` in those fields: `stat` field 15.
 */
const STIME_FIELD = 12;

/**
 Terminal number the fixture writes for a process that has a controlling terminal: a pseudoterminal of the shape this host's
 sessions hold, read from `/proc/<pid>/stat` field 7 of one on 2026-12-04 (major 136, minor 0, so `136 << 8`).
 */
export const FIXTURE_CONTROLLING_TERMINAL = 34_816;

/**
 Builds the channel a pass tells the desktop through, recording instead of reaching one, so a test reads what the owner would
 have been shown and no suite ever opens a notification on this machine's desktop.

 @returns the channel to hand a pass, and the notifications it sent in order

 @example
 ```ts
 const { notify, sent, } = notificationRecorder();
 notify({ title: 'x', body: 'y', },);
 sent; // [{ title: 'x', body: 'y' }]
 ```
 */
export function notificationRecorder(): Readonly<{
  notify: NotifyDesktop;
  sent: Readonly<{
    title: string;
    body: string;
    channel: NotificationChannel;
  }>[];
}> {
  /**
   Notifications sent so far.
   */
  const sent: {
    title: string;
    body: string;
    channel: NotificationChannel;
  }[] = [];
  return {
    notify: function record(notification: Readonly<{
      title: string;
      body: string;
      channel: NotificationChannel;
    }>,): void {
      sent.push({ ...notification, },);
    },
    sent,
  };
}

/**
 Writes one process into a fixture's `/proc`, so a pass reads a process table the test decided.

 The `stat` line holds the program name between parentheses and then the fields a kernel writes, with the state first, the
 POSIX session at `stat` field 6, the controlling terminal at field 7 and the start time at field 22, which is the field a
 pass reads for a process's age; `status` holds the `VmRSS` line and `cgroup` the `0::` line naming the cgroup leaf.

 A process inherits its parent's POSIX session unless it leads one of its own, which is the kernel's rule: Claude Code starts
 a command hook with a session of its own and no controlling terminal, and every other child of a session inside the
 session's own session with the session's terminal.

 @param root - root of the fixture host
 
 @param pid - process id to write
 
 @param comm - program name the kernel holds for it, at most 15 characters
 
 @param parentPid - its parent's process id
 
 @param startTicks - its start time in clock ticks since the fixture's `proc/uptime` origin
 
 @param residentKb - its resident memory in kB
 
 @param cgroupLeaf - last component of the cgroup it runs in
 
 @param leadsOwnSession - whether the process leads a POSIX session of its own, which is how Claude Code starts a command
 hook; a process that does not inherits its parent's session and holds a controlling terminal

 @param controllingTerminal - the terminal the process controls, which only a test of a program that opens a terminal after
 leading a session of its own needs to set; by default a process that leads its own session has none and one that does not
 holds the fixture's terminal

 @param bytes - what the process's `io` file reports as `rchar`, the bytes it has read; 0 for a process that does nothing

 @param cpuTicks - what its `stat` line reports as `utime`, the processor time it has used; 0 for a process that does nothing

 @example
 ```ts
 await writeProcess({ root, pid: 4242, comm: 'claude', parentPid: 1, startTicks: 100_000_000, residentKb: 409_600, cgroupLeaf: TOOL_CGROUP_LEAF, },);
 ```
 */
export async function writeProcess({
  root,
  pid,
  comm,
  parentPid,
  startTicks,
  residentKb,
  cgroupLeaf,
  leadsOwnSession = false,
  controllingTerminal = leadsOwnSession ? NO_CONTROLLING_TERMINAL : FIXTURE_CONTROLLING_TERMINAL,
  bytes = 0,
  cpuTicks = 0,
}: Readonly<{
  root: string;
  pid: number;
  comm: string;
  parentPid: number;
  startTicks: number;
  residentKb: number;
  cgroupLeaf: string;
  leadsOwnSession?: boolean;
  controllingTerminal?: number;
  bytes?: number;
  cpuTicks?: number;
}>,): Promise<void> {
  /**
   Directory of that process in the fixture's proc tree.
   */
  const dir = join(
    root,
    'proc',
    String(pid,),
  );
  await mkdir(
    dir,
    { recursive: true, },
  );
  /**
   The fields a kernel writes after the program name: state first, the processor time at fields 14 and 15, the POSIX session
   at field 6, the controlling terminal at field 7, and the start time at field 22.
   */
  const fields = [
    'S',
    String(parentPid,),
    leadsOwnSession ? String(pid,) : String(parentPid,),
    leadsOwnSession ? String(pid,) : String(parentPid,),
    String(controllingTerminal,),
    '-1',
    '4194560',
    '0',
    '0',
    '0',
    '0',
    String(cpuTicks,),
    '0',
    '0',
    '0',
    '20',
    '0',
    '1',
    '0',
    String(startTicks,),
  ];
  await writeFile(
    join(
      dir,
      'stat',
    ),
    `${String(pid,)} (${comm}) ${fields.join(' ',)}\n`,
  );
  await writeFile(
    join(
      dir,
      'status',
    ),
    `Name:\t${comm}\nState:\tS (sleeping)\nVmRSS:\t${String(residentKb,)} kB\n`,
  );
  await writeFile(
    join(
      dir,
      'cgroup',
    ),
    `0::/user.slice/user-1000.slice/user@1000.service/app.slice/${cgroupLeaf}\n`,
  );
  await writeFile(
    join(
      dir,
      'io',
    ),
    `rchar: ${String(bytes,)}\nwchar: 0\nsyscr: 0\nsyscw: 0\nread_bytes: 0\nwrite_bytes: 0\ncancelled_write_bytes: 0\n`,
  );
}

/**
 Rewrites the two counters of one process in a fixture's `/proc`: the bytes its `io` file reports and the processor time its
 `stat` line reports, so a control decides what one interval moved.

 @param root - root of the fixture host

 @param pid - the process whose counters to rewrite

 @param bytes - what its `io` file is to report as `rchar`

 @param cpuTicks - what its `stat` line is to report as `utime`

 @throws Error when the process's `stat` line is not there or holds no name

 @example
 ```ts
 await writeProcessProgress({ root, pid: 4010, bytes: 1, cpuTicks: 0, },);
 ```
 */
export async function writeProcessProgress({
  root,
  pid,
  bytes,
  cpuTicks,
}: Readonly<{
  root: string;
  pid: number;
  bytes: number;
  cpuTicks: number;
}>,): Promise<void> {
  /**
   Directory of that process in the fixture's proc tree.
   */
  const dir = join(
    root,
    'proc',
    String(pid,),
  );
  /**
   The process's `stat` line as it stands.
   */
  const {
    comm,
    fields,
  } = statPartsOf(await readFile(
    join(
      dir,
      'stat',
    ),
    'utf8',
  ),);
  /**
   The same fields with the processor time replaced.
   */
  const updated = [...fields,];
  updated[UTIME_FIELD] = String(cpuTicks,);
  updated[STIME_FIELD] = '0';
  await writeFile(
    join(
      dir,
      'stat',
    ),
    `${String(pid,)} (${comm}) ${updated.join(' ',)}\n`,
  );
  await writeFile(
    join(
      dir,
      'io',
    ),
    `rchar: ${String(bytes,)}\nwchar: 0\nsyscr: 0\nsyscw: 0\nread_bytes: 0\nwrite_bytes: 0\ncancelled_write_bytes: 0\n`,
  );
}

/**
 Writes the fixture's `proc/uptime`, the origin of every written process's start ticks.

 @param root - root of the fixture host
 
 @param seconds - seconds since boot the pass is to read

 @example
 ```ts
 await writeUptime({ root, seconds: 1_000_300, },);
 ```
 */
export async function writeUptime({
  root,
  seconds,
}: Readonly<{
  root: string;
  seconds: number;
}>,): Promise<void> {
  await writeFile(
    join(
      root,
      'proc',
      'uptime',
    ),
    `${seconds.toFixed(2)} 0.00\n`,
  );
}

/**
 Writes the fixture's `proc/meminfo`, so a test decides how short the fixture host's memory is.

 @param root - root of the fixture host
 
 @param totalKb - `MemTotal` in kB
 
 @param availableKb - `MemAvailable` in kB

 @example
 ```ts
 await writeMeminfo({ root, totalKb: 67_108_864, availableKb: 4_194_304, },);
 ```
 */
export async function writeMeminfo({
  root,
  totalKb,
  availableKb,
}: Readonly<{
  root: string;
  totalKb: number;
  availableKb: number;
}>,): Promise<void> {
  await writeFile(
    join(
      root,
      'proc',
      'meminfo',
    ),
    `MemTotal:       ${String(totalKb,)} kB\nMemAvailable:   ${String(availableKb,)} kB\n`,
  );
}

/**
 Builds the ending a test hands a pass: one that records every signal instead of sending one, so no test signals a process at
 all and the assertions read what would have gone to which process.

 @param mode - whether the pass would end a hook run or only report that it would
 
 @param intervalMs - milliseconds between two passes, injected so that no control waits out the watcher's real interval

 @returns the ending, and the signals it recorded in order, as `<signal> <pid>`

 @example
 ```ts
 const ending = recordingEnding({ mode: 'end', intervalMs: 20, },);
 ending.sent; // ['SIGTERM 4010'] after a pass that ended that run
 ```
 */
export function recordingEnding({
  mode,
  intervalMs,
}: Readonly<{
  mode: HookRunEndingMode;
  intervalMs: number;
}>,): HookRunEnding & { sent: string[] } {
  /**
   Signals recorded so far.
   */
  const sent: string[] = [];
  return {
    mode,
    intervalMs,
    sent,
    send: function record(request: Readonly<{
      pid: number;
      signal: NodeJS.Signals
    }>,): SignalDelivery {
      sent.push(`${request.signal} ${String(request.pid,)}`,);
      return { state: 'sent', };
    },
  };
}
