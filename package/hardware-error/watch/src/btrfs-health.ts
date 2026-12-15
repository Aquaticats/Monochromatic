// Every Btrfs filesystem's per-device error counters, read at every counter pass: a first non-zero line is
// a finding, every later change is a finding, and a tree that cannot be read is said once with its reason
// and never taken as a clean reading.

import {
  found,
  NOT_FOUND,
  type Found,
} from './found.ts';
import {
  healthFinding,
  type Attempt,
} from './health-reading.ts';
import type { TreeReader, } from './read-tree.ts';
import type {
  BtrfsErrorStatsSnapshot,
  Finding,
} from './types.ts';

/**
 The kind of finding a Btrfs error counter reading makes.
 */
const KIND_BTRFS_ERROR_STATS = 'btrfs-error-stats';

/**
 The folder under one filesystem's sysfs folder that holds every device's error counter file.
 */
const BTRFS_DEVINFO_FOLDER = 'devinfo';

/**
 The device error counter file Btrfs publishes under `devinfo/<device>/`.
 */
const BTRFS_ERROR_STATS_FILE = 'error_stats';

/**
 Says why a folder or file could not be read from the tree's answer.
 
 @param path - the path that could not be read
 
 @param denied - whether the operating system refused this account the read
 
 @returns the reason in words a reader can act on

 @example
 ```ts
 whyUnreadable({ path: '/sys/fs/btrfs', denied: true, },);
 ```
 */
function whyUnreadable({
  path,
  denied,
}: Readonly<{
  path: string;
  denied?: boolean;
}>): string {
  return denied === true
    ? `${path} refused this account the read`
    : `${path} is not there`;
}

/**
 Reads every non-zero line of every device's `error_stats` under the Btrfs sysfs root.
 
 @param tree - the host being read
 
 @param root - the Btrfs sysfs root
 
 @returns the non-zero lines with their file paths, or why the tree could not be read

 @example
 ```ts
 await readBtrfsLines({ tree, root: '/sys/fs/btrfs', },);
 ```
 */
async function readBtrfsLines({
  tree,
  root,
}: Readonly<{
  tree: TreeReader;
  root: string;
}>): Promise<Attempt<readonly string[]>> {
  /**
   The filesystem folders under the Btrfs sysfs root.
   */
  const filesystems = await tree.list(root,);
  if (!filesystems.found) {
    return {
      ok: false,
      reason: whyUnreadable({
        path: root,
        ...(filesystems.denied === undefined ? {} : { denied: filesystems.denied, }),
      },),
    };
  }
  /**
   The non-zero error lines gathered so far, each carrying the file it came from.
   */
  const rows: string[] = [];
  for (const filesystem of filesystems.value) {
    if (!filesystem.isDirectory) continue;
    /**
     The folder holding this filesystem's device folders.
     */
    const devinfo = `${root}/${filesystem.name}/${BTRFS_DEVINFO_FOLDER}`;
    /**
     This filesystem's device folders.
     */
    /* oxlint-disable-next-line eslint/no-await-in-loop -- one filesystem at a time, in the order the kernel lists them, so the first unreadable device names itself before a later read could hide it. */
    const devices = await tree.list(devinfo,);
    if (!devices.found) {
      return {
        ok: false,
        reason: whyUnreadable({
          path: devinfo,
          ...(devices.denied === undefined ? {} : { denied: devices.denied, }),
        },),
      };
    }
    for (const device of devices.value) {
      if (!device.isDirectory) continue;
      /**
       This device's error counter file.
       */
      const file = `${devinfo}/${device.name}/${BTRFS_ERROR_STATS_FILE}`;
      /**
       The file's text, or the absence when it cannot be read.
       */
      /* oxlint-disable-next-line eslint/no-await-in-loop -- one device at a time, in the order the kernel lists them, so the first unreadable device names itself before a later read could hide it. */
      const read = await tree.read(file,);
      if (!read.found) {
        return {
          ok: false,
          reason: whyUnreadable({
            path: file,
            ...(read.denied === undefined ? {} : { denied: read.denied, }),
          },),
        };
      }
      for (const line of read.value
        .split('\n',)) {
        /**
         The line without surrounding whitespace.
         */
        const trimmed = line
          .trim();
        if (trimmed === '') continue;
        /**
         The line's whitespace-separated fields, whose second is the count.
         */
        const fields = trimmed.split(' ',)
          .filter(function notEmpty(field,) {
            return field !== '';
          },);
        /**
         The count as the kernel printed it.
         */
        const [, countText,] = fields;
        if (countText === undefined) continue;
        /**
         The count as a number, which is not zero for an error line.
         */
        const count = Number(countText,);
        if (Number.isNaN(count,) || (count === 0)) continue;
        rows.push(`${file}: ${trimmed}`,);
      }
    }
  }
  return {
    ok: true,
    value: rows,
  };
}

/**
 Compares one readable Btrfs reading with the snapshot the last pass left.
 
 @param previous - the snapshot the last pass left
 
 @param nonZero - the canonical non-zero lines read now, empty when every count was zero
 
 @param at - ISO 8601 time of the pass
 
 @returns the finding this reading makes, or the absence

 @example
 ```ts
 btrfsReading({ previous: {}, nonZero: '', at, },);
 ```
 */
function btrfsReading({
  previous,
  nonZero,
  at,
}: Readonly<{
  previous?: BtrfsErrorStatsSnapshot;
  nonZero: string;
  at: string;
}>): Found<Finding> {
  /**
   The reason a non-zero Btrfs device error counter matters, shared by a first bad reading and a change.
   */
  const reason = 'A non-zero line in a Btrfs device\'s error_stats is a checksum, read, write, flush, correction or generation error the filesystem counted; a faulty CPU, wrong memory or a failing device can cause one.';
  if (previous?.lastNonZero === undefined) {
    if (nonZero === '') return NOT_FOUND;
    return found(healthFinding({
      kind: KIND_BTRFS_ERROR_STATS,
      source: 'btrfs-error-stats',
      message: `btrfs error stats not clean at its start: [${nonZero}]`,
      reason,
      at,
    },),);
  }
  if (previous.lastNonZero === nonZero) return NOT_FOUND;
  return found(healthFinding({
    kind: KIND_BTRFS_ERROR_STATS,
    source: 'btrfs-error-stats',
    message: `btrfs error stats changed from [${previous.lastNonZero}] to [${nonZero}]`,
    reason,
    at,
  },),);
}

/**
 Reads the Btrfs error counters and turns one attempt into the snapshot to keep, the finding it made and any
 first notice of a tree that could not be read.
 
 @param tree - the host being read
 
 @param root - the Btrfs sysfs root
 
 @param previous - the snapshot the last pass left
 
 @param at - ISO 8601 time of the pass
 
 @returns the snapshot, finding and notice

 @example
 ```ts
 await btrfsPass({ tree, root: '/sys/fs/btrfs', previous: {}, at, },);
 ```
 */
export async function btrfsPass({
  tree,
  root,
  previous,
  at,
}: Readonly<{
  tree: TreeReader;
  root: string;
  previous?: BtrfsErrorStatsSnapshot;
  at: string;
}>): Promise<Readonly<{
  snapshot: BtrfsErrorStatsSnapshot;
  finding: Found<Finding>;
  notice?: string;
}>> {
  /**
   What this pass's Btrfs read gave.
   */
  const attempt = await readBtrfsLines({
    tree,
    root,
  },);
  if (!attempt.ok) {
    return {
      snapshot: {
        ...(previous?.lastNonZero === undefined ? {} : { lastNonZero: previous.lastNonZero, }),
        unreadable: attempt.reason,
      },
      finding: NOT_FOUND,
      ...(previous?.unreadable === attempt.reason
        ? {}
        : { notice: `SOURCES-FAILED btrfs-error-stats: ${attempt.reason}; the Btrfs error counts are not read as clean`, }),
    };
  }
  /**
   The canonical text of this pass's non-zero lines.
   */
  const nonZero = attempt.value
    .join('; ',);
  return {
    snapshot: { lastNonZero: nonZero, },
    finding: btrfsReading({
      ...(previous === undefined ? {} : { previous, }),
      nonZero,
      at,
    },),
  };
}
