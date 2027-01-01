// Every Btrfs file system's per-device error counters, read at every counter pass: each file system is
// read and compared on its own, a first non-zero line or any later change is a finding, and a file
// system that cannot be read is said once with its reason and never taken as a clean reading. One
// unreadable file system never hides another's reading.

import {
  found,
  NOT_FOUND,
  type Found,
} from './found.ts';
import {
  readFileSystem,
} from './btrfs-file-system.ts';
import {
  healthFinding,
  type Attempt,
} from './health-reading.ts';
import type { TreeReader, } from './read-tree.ts';
import type {
  BtrfsErrorStatsSnapshot,
  BtrfsFileSystemSnapshot,
  Finding,
} from './types.ts';

/**
 The kind of finding a Btrfs error counter reading makes.
 */
const KIND_BTRFS_ERROR_STATS = 'btrfs-error-stats';

/**
 Says why the Btrfs sysfs root could not be listed.
 
 @param root - the root path
 
 @param denied - whether the operating system refused this account the listing
 
 @returns the reason in words a reader can act on, with no file system identifier

 @example
 ```ts
 whyRootUnreadable({ root: '/sys/fs/btrfs', denied: true, },);
 ```
 */
function whyRootUnreadable({
  root,
  denied,
}: Readonly<{
  root: string;
  denied?: boolean;
}>): string {
  return denied === true
    ? `${root} refused this account the read`
    : `${root} is not there`;
}

/**
 Compares one file system's readable reading with the snapshot the last pass left for it.
 
 @param previous - this file system's snapshot from the last pass
 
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
  previous?: BtrfsFileSystemSnapshot;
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
      message: `the file system: btrfs error stats not clean at its start: [${nonZero}]`,
      reason,
      at,
    },),);
  }
  if (previous.lastNonZero === nonZero) return NOT_FOUND;
  return found(healthFinding({
    kind: KIND_BTRFS_ERROR_STATS,
    source: 'btrfs-error-stats',
    message: `the file system: btrfs error stats changed from [${previous.lastNonZero}] to [${nonZero}]`,
    reason,
    at,
  },),);
}

/**
 Reads every file system under the Btrfs sysfs root and compares each with its own snapshot from the last
 pass.
 
 @param tree - the host being read
 
 @param root - the Btrfs sysfs root
 
 @param previous - the snapshot the last pass left
 
 @param at - ISO 8601 time of the pass
 
 @returns the snapshot to keep, the findings, and any first notice of an unreadable source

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
  findings: readonly Finding[];
  notices: readonly string[];
}>> {
  /**
   The entries under the Btrfs sysfs root.
   */
  const listed = await tree.list(root,);
  if (!listed.found) {
    /**
     Why the root could not be listed.
     */
    const reason = whyRootUnreadable({
      root,
      ...(listed.denied === undefined ? {} : { denied: listed.denied, }),
    },);
    return {
      snapshot: {
        ...(previous?.fileSystems === undefined ? {} : { fileSystems: previous.fileSystems, }),
        unreadable: reason,
      },
      findings: [],
      notices: previous?.unreadable === reason
        ? []
        : [`SOURCES-FAILED btrfs-error-stats: ${reason}; the Btrfs error counts are not read as clean`,],
    };
  }
  /**
   Each file system's snapshot from the last pass, by its opaque key.
   */
  const previousByKey = new Map((previous?.fileSystems ?? [])
    .map(function toEntry(entry,) {
      return [
        entry.key,
        entry,
      ] as const;
    },),);
  /**
   The file system snapshots this pass keeps.
   */
  const fileSystems: BtrfsFileSystemSnapshot[] = [];
  /**
   The findings this pass made, in the order the kernel lists the file systems.
   */
  const findings: Finding[] = [];
  /**
   The notices this pass says about file systems that could not be read.
   */
  const notices: string[] = [];
  for (const entry of listed.value) {
    if (!entry.isDirectory) continue;
    /**
     This folder's reading, or the absence when it is not a file system.
     */
    /* oxlint-disable-next-line eslint/no-await-in-loop -- one file system at a time, in the kernel's order, so each file system is read and compared on its own. */
    const reading = await readFileSystem({
      tree,
      root,
      folderName: entry.name,
    },);
    if (!reading.found) continue;
    /**
     The filesystem's reading.
     */
    const { value, } = reading;
    /**
     This file system's snapshot from the last pass, when it had one.
     */
    const prior = previousByKey.get(value.key,);
    if (value.unreadable !== undefined) {
      fileSystems.push({
        key: value.key,
        ...(prior?.lastNonZero === undefined ? {} : { lastNonZero: prior.lastNonZero, }),
        unreadable: value.unreadable,
      },);
      if (prior?.unreadable !== value.unreadable) {
        notices.push(`SOURCES-FAILED btrfs-error-stats: ${value.unreadable}; the Btrfs error counts are not read as clean`,);
      }
      continue;
    }
    /**
     This pass's non-zero error lines for this file system.
     */
    const nonZero = value.nonZero ?? '';
    fileSystems.push({
      key: value.key,
      lastNonZero: nonZero,
    },);
    /**
     The finding this file system's reading makes, when it is bad or changed.
     */
    const finding = btrfsReading({
      ...(prior === undefined ? {} : { previous: prior, }),
      nonZero,
      at,
    },);
    if (finding.found) findings.push(finding.value,);
  }
  return {
    snapshot: { fileSystems, },
    findings,
    notices,
  };
}
