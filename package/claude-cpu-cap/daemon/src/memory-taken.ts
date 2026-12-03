/**
 How much of the host's memory is in use, read through the watcher's own `/proc` root.

 The figure is the repository's own: memory is judged by `MemAvailable` plus the ZFS ARC above its `c_min`, because
 `MemAvailable` leaves the ARC out and a guard that reads it alone sees less room than there is
 (`doc/troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md`).

 @module
 */

import { join, } from 'node:path';
import {
  KIB_PER_MIB,
  MIB_PER_GIB,
} from './constants.ts';
import { readTextOrEmpty, } from './files.ts';
import type { MemoryReading, } from './types.ts';

/**
 Pattern of the `MemTotal` line of `/proc/meminfo`, in kB.
 */
const MEM_TOTAL = /^MemTotal:\s+(\d+) kB$/m;

/**
 Pattern of the `MemAvailable` line of `/proc/meminfo`, in kB.
 */
const MEM_AVAILABLE = /^MemAvailable:\s+(\d+) kB$/m;

/**
 Pattern of one `arcstats` row: name, type, value.
 */
const ARC_VALUE_PREFIX = '\\s+\\d+\\s+';

/**
 Reads one numeric value out of the ZFS `arcstats` file.

 @param text - contents of `arcstats`, empty when this host has no ZFS

 @param name - row to read, such as `size`

 @returns the value, or 0 when the row is absent

 @example
 ```ts
 arcValue({ text: 'size 4 10737418240\n', name: 'size', },); // 10737418240
 ```
 */
export function arcValue({
  text,
  name,
}: Readonly<{
  text: string;
  name: string;
}>,): number {
  /**
   The matched row of that name.
   */
  const match = new RegExp(`^${name}${ARC_VALUE_PREFIX}(\\d+)$`, 'm',).exec(text,);
  return match === null ? 0 : Number(match[1],);
}

/**
 Reads how much of the host's memory is in use.

 @param procRoot - directory of the proc filesystem, `/proc` on a live host

 @returns the taken percent, the room and the total, in MiB

 @throws when `<procRoot>/meminfo` has no `MemTotal` or `MemAvailable` line

 @example
 ```ts
 const memory = await readMemoryTaken({ procRoot: '/proc', },);
 memory.takenPercent; // 44.4
 ```
 */
export async function readMemoryTaken({ procRoot, }: Readonly<{
  procRoot: string;
}>,): Promise<MemoryReading> {
  /**
   Contents of `/proc/meminfo`.
   */
  const meminfo = await readTextOrEmpty(join(
    procRoot,
    'meminfo',
  ),);
  /**
   The matched `MemTotal` and `MemAvailable` lines, in kB.
   */
  const total = MEM_TOTAL.exec(meminfo,);
  const available = MEM_AVAILABLE.exec(meminfo,);
  if ((total === null) || (available === null)) {
    throw new Error(`${join(
      procRoot,
      'meminfo',
    )} has no MemTotal or no MemAvailable line; the host's memory cannot be judged`,);
  }
  /**
   Total memory in kB.
   */
  const totalKb = Number(total[1],);
  /**
   Available memory in kB, as the kernel reports it.
   */
  const availableKb = Number(available[1],);
  /**
   Contents of the ZFS `arcstats` file, empty on a host without ZFS.
   */
  const arcstats = await readTextOrEmpty(join(
    procRoot,
    'spl',
    'kstat',
    'zfs',
    'arcstats',
  ),);
  /**
   ARC size and its minimum, in bytes; both 0 when the file is absent.
   */
  const arcSize = arcValue({
    text: arcstats,
    name: 'size',
  },);
  const arcMin = arcValue({
    text: arcstats,
    name: 'c_min',
  },);
  /**
   The ARC's room above its minimum, in kB, which the kernel can hand back.
   */
  const arcAboveMinKb = Math.max(
    0,
    arcSize - arcMin,
  ) / KIB_PER_MIB;
  /**
   Room in kB: what the kernel reports available plus the ARC it can reclaim.
   */
  const roomKb = availableKb + arcAboveMinKb;
  if (totalKb === 0) {
    throw new Error(`${join(
      procRoot,
      'meminfo',
    )} reports MemTotal of 0 kB; the host's memory cannot be judged`,);
  }
  return {
    takenPercent: 100 * (1 - roomKb / totalKb),
    roomMib: roomKb / KIB_PER_MIB,
    totalMib: totalKb / KIB_PER_MIB,
    availableMib: availableKb / KIB_PER_MIB,
    arcAboveMinMib: arcAboveMinKb / KIB_PER_MIB,
  };
}

/**
 Formats a MiB quantity as GiB with one decimal, for an alert line.

 @param mib - quantity in MiB

 @returns the same quantity in GiB, one decimal

 @example
 ```ts
 gibText(4_300,); // '4.2'
 ```
 */
export function gibText(mib: number,): string {
  return (mib / MIB_PER_GIB).toFixed(1,);
}
