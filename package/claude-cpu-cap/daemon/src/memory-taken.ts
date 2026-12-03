/**
 How much of the host's memory is in use, read through the watcher's own `/proc` root.

 The figure is the repository's own: memory is judged by `MemAvailable` plus the ZFS ARC above its `c_min`, because
 `MemAvailable` leaves the ARC out and a guard that reads it alone sees less room than there is
 (`doc/troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md`).

 @module
 */

import { join, } from 'node:path';
import {
  ABSENT,
  KIB_PER_MIB,
  MIB_PER_GIB,
  NOT_MEASURED,
} from './constants.ts';
import {
  firstFieldOf,
  readTextOrEmpty,
  textAfterLinePrefix,
} from './files.ts';
import type { MemoryReading, } from './types.ts';

/**
 Name of the `MemTotal` field of `meminfo`, in kB.
 */
const MEM_TOTAL_FIELD = 'MemTotal:';

/**
 Name of the `MemAvailable` field of `meminfo`, in kB.
 */
const MEM_AVAILABLE_FIELD = 'MemAvailable:';

/**
 Reads one field of a kernel file that holds kilobytes.

 @param text - contents of the file

 @param field - name the line starts with, such as `MemTotal:`

 @returns the first number on that line, in kB, or {@link NOT_MEASURED} when the line is absent or holds no number

 @example
 ```ts
 kilobytesOf({ text: 'MemTotal:       67108864 kB\n', field: 'MemTotal:', },); // 67108864
 ```
 */
export function kilobytesOf({
  text,
  field,
}: Readonly<{
  text: string;
  field: string;
}>,): number {
  /**
   What follows the field's name on its line.
   */
  const rest = textAfterLinePrefix({
    text,
    prefix: field,
  },);
  if (rest === ABSENT) return NOT_MEASURED;
  return Number(firstFieldOf(rest,),);
}

/**
 Position of the value in one `arcstats` row: the name is at 0, the type at 1 and the value at 2.
 */
const VALUE_COLUMN = 2;

/**
 Reads one value out of the ZFS `arcstats` file.

 Each line of that file is a name, a type and a value, separated by spacing.

 @param text - contents of `arcstats`, empty when this host has no ZFS

 @param name - row to read, such as `size`

 @returns the value in bytes, or {@link NOT_MEASURED} when the row is absent

 @example
 ```ts
 arcValue({ text: 'size                            4    10737418240\n', name: 'size', },); // 10737418240
 ```
 */
export function arcValue({
  text,
  name,
}: Readonly<{
  text: string;
  name: string;
}>,): number {
  for (const line of text.split('\n',)) {
    /**
     The line's fields, without the spacing that aligns them.
     */
    const fields = line.trim()
      .split(' ',)
      .filter(function isNotEmpty(field,): boolean {
        return field !== '';
      },);
    if (fields[0] !== name) continue;
    /**
     The value column of that row, which is the third field: name, type and value.
     */
    const value = fields.at(VALUE_COLUMN,);
    if (value === undefined) return NOT_MEASURED;
    return Number(value,);
  }
  return NOT_MEASURED;
}

/**
 Reads how much of the host's memory is in use.

 @param procRoot - directory of the proc filesystem, `/proc` on a live host

 @returns the taken percent, the room and the total, in MiB

 @throws Error when `<procRoot>/meminfo` has no `MemTotal` or no `MemAvailable` line, so the host's memory cannot be judged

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
   Path of the memory file this pass reads.
   */
  const meminfoPath = join(
    procRoot,
    'meminfo',
  );
  /**
   Contents of that file.
   */
  const meminfo = await readTextOrEmpty(meminfoPath,);
  /**
   Total memory in kB.
   */
  const totalKb = kilobytesOf({
    text: meminfo,
    field: MEM_TOTAL_FIELD,
  },);
  /**
   Available memory in kB, as the kernel reports it.
   */
  const availableKb = kilobytesOf({
    text: meminfo,
    field: MEM_AVAILABLE_FIELD,
  },);
  if (Number.isNaN(totalKb,) || Number.isNaN(availableKb,)) {
    throw new Error(`${meminfoPath} has no MemTotal or no MemAvailable line; the host's memory cannot be judged`,);
  }
  if (totalKb === 0) {
    throw new Error(`${meminfoPath} reports MemTotal of 0 kB; the host's memory cannot be judged`,);
  }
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
   ARC size and its minimum, in bytes, or {@link NOT_MEASURED} when the file is absent.
   */
  const arcSize = arcValue({
    text: arcstats,
    name: 'size',
  },);
  /**
   The ARC's minimum, in bytes.
   */
  const arcMin = arcValue({
    text: arcstats,
    name: 'c_min',
  },);
  /**
   ARC size in bytes, 0 on a host without ZFS, where the field is `NaN` rather than absent.
   */
  const arcSizeBytes = Number.isNaN(arcSize,) ? 0 : arcSize;
  /**
   The ARC's minimum in bytes, 0 on a host without ZFS.
   */
  const arcMinBytes = Number.isNaN(arcMin,) ? 0 : arcMin;
  /**
   The ARC's room above its minimum, in kB, which the kernel can hand back.
   */
  const arcAboveMinKb = Math.max(
    0,
    arcSizeBytes - arcMinBytes,
  ) / KIB_PER_MIB;
  /**
   Room in kB: what the kernel reports available plus the ARC it can reclaim.
   */
  const roomKb = availableKb + arcAboveMinKb;
  return {
    takenPercent: 100 * (1 - (roomKb
      / totalKb)),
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
