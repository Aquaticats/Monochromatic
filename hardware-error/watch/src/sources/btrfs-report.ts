// What the source inventory says about the Btrfs error counters, from the root's own listing.

import { BTRFS_SYSFS_ROOT, } from '../constants.ts';
import type { Found, } from '../found.ts';
import type { TreeEntry, } from '../read-tree.ts';
import type { SourceReport, } from '../types.ts';

/**
 Says which state the Btrfs sysfs root is in and why, from the listing the probes took.
 
 @param btrfs - the root's entries, the refusal, or the absence
 
 @returns the state and the sentence the inventory holds

 @example
 ```ts
 btrfsSourceReport(NOT_FOUND,); // { state: 'absent', detail: '... is not there ...' }
 ```
 */
export function btrfsSourceReport(btrfs: Found<readonly TreeEntry[]>,): Readonly<{
  state: SourceReport['state'];
  detail: string;
}> {
  if (btrfs.found) {
    return {
      state: 'read',
      detail: `read every minute under ${BTRFS_SYSFS_ROOT} for each folder holding a devinfo folder, which is what marks a file system there; a first non-zero line or any later change is recorded as hard evidence`,
    };
  }
  if (btrfs.denied === true) {
    return {
      state: 'not-permitted',
      detail: `${BTRFS_SYSFS_ROOT} refused this account the read, so the Btrfs error counts are not read`,
    };
  }
  return {
    state: 'absent',
    detail: `${BTRFS_SYSFS_ROOT} is not there, so this machine has no Btrfs error count to read`,
  };
}
