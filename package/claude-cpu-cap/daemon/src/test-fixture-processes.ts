/**
 The parts of a fixture host whose process table a test decides: the processes its `/proc` holds, the uptime their start ticks
 count from, the memory the host reports, and the channel a pass tells a desktop through.

 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import type { NotifyDesktop, } from './types.ts';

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
    body: string
  }>[];
}> {
  /**
   Notifications sent so far.
   */
  const sent: {
    title: string;
    body: string
  }[] = [];
  return {
    notify: function record(notification: Readonly<{
      title: string;
      body: string;
    }>,): void {
      sent.push({ ...notification, },);
    },
    sent,
  };
}

/**
 Writes one process into a fixture's `/proc`, so a pass reads a process table the test decided.

 The `stat` line holds the program name between parentheses and then the fields a kernel writes, with the state first and
 the start time at `stat` field 22, which is the field a pass reads for a process's age; `status` holds the `VmRSS` line and
 `cgroup` the `0::` line naming the cgroup leaf.

 @param root - root of the fixture host
 
 @param pid - process id to write
 
 @param comm - program name the kernel holds for it, at most 15 characters
 
 @param parentPid - its parent's process id
 
 @param startTicks - its start time in clock ticks since the fixture's `proc/uptime` origin
 
 @param residentKb - its resident memory in kB
 
 @param cgroupLeaf - last component of the cgroup it runs in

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
}: Readonly<{
  root: string;
  pid: number;
  comm: string;
  parentPid: number;
  startTicks: number;
  residentKb: number;
  cgroupLeaf: string;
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
   The fields a kernel writes after the program name: state first, parent process id at field 4, start time at field 22.
   */
  const fields = [
    'S',
    String(parentPid,),
    String(pid,),
    String(pid,),
    '0',
    '-1',
    '4194560',
    '0',
    '0',
    '0',
    '0',
    '0',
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
