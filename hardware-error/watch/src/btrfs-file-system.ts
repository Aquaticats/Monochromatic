// Reading one Btrfs file system's device error counters from its sysfs folder, and deciding whether a
// folder under `/sys/fs/btrfs` is a file system at all.
//
// In this kernel's `fs/btrfs/sysfs.c` (v7.3.8, gregkh/linux), `btrfs_init_sysfs()` creates the
// `/sys/fs/btrfs` kset and puts the `features` attribute group directly on it, and with CONFIG_BTRFS_DEBUG
// also the `debug` attribute group. Those are the names it creates beside the per-file-system folders.
// `btrfs_sysfs_add_fsid()` creates each file system as a kobject named `%pU` (the fsid) and creates
// `devices` and `devinfo` inside it; `btrfs_sysfs_add_fs_devices()` adds each device under `devinfo` with
// its `error_stats` attribute. So a direct child folder holding `devinfo` is a file system, and one without
// `devinfo` (such as `features`, or `debug` when built) is passed over silently. A `devinfo` listing that
// was refused is an unreadable file system, not a non-file-system folder.

import { createHash, } from 'node:crypto';
import {
  found,
  NOT_FOUND,
  type Found,
} from './found.ts';
import type { TreeReader, } from './read-tree.ts';

/**
 The folder under one file system's sysfs folder that holds every device's error counter file.
 */
const BTRFS_DEVINFO_FOLDER = 'devinfo';

/**
 The device error counter file Btrfs publishes under `devinfo/<device>/`.
 */
const BTRFS_ERROR_STATS_FILE = 'error_stats';

/**
 Hex characters kept from the hash that keys one file system's snapshot without writing its identifier.
 */
const FILE_SYSTEM_KEY_HEX_CHARS = 16;

/**
 What one file system's read gave.
 */
export type FileSystemReading = {
  /**
   The opaque short key derived from the kernel's folder name.
   */
  readonly key: string;
  /**
   The canonical non-zero error lines, empty when every count was zero; absent when the read failed.
   */
  readonly nonZero?: string;
  /**
   Why this file system could not be read, when it could not.
   */
  readonly unreadable?: string;
};

/**
 Keys one file system's snapshot without writing its sysfs folder name, which is the private fsid.
 
 @param folderName - the kernel's folder name under `/sys/fs/btrfs`
 
 @returns a short opaque hex key

 @example
 ```ts
 fileSystemKey('the-file-system',);
 ```
 */
function fileSystemKey(folderName: string,): string {
  return createHash('sha256',)
    .update(folderName,)
    .digest('hex',)
    .slice(
    0,
    FILE_SYSTEM_KEY_HEX_CHARS,
    );
}

/**
 Reads the non-zero lines of one device's `error_stats` file.
 
 @param text - the file's text
 
 @param relative - the device file's path relative to the file system, without its private folder name
 
 @returns one canonical non-zero line per counter that is not zero

 @example
 ```ts
 nonZeroLines({ text: 'write_errs 2\nread_errs 0\n', relative: 'devinfo/1/error_stats', },);
 ```
 */
function nonZeroLines({
  text,
  relative,
}: Readonly<{
  text: string;
  relative: string;
}>): readonly string[] {
  /**
   The non-zero lines gathered so far.
   */
  const rows: string[] = [];
  for (const line of text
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
    rows.push(`${relative}: ${trimmed}`,);
  }
  return rows;
}

/**
 Reads one direct child folder of `/sys/fs/btrfs` if it is a file system, or answers the absence when it has
 no `devinfo` folder and is therefore not a file system.
 
 @param tree - the host being read
 
 @param root - the Btrfs sysfs root
 
 @param folderName - one direct child folder's name
 
 @returns the file system's reading, or the absence when the folder is not a file system

 @example
 ```ts
 await readFileSystem({ tree, root: '/sys/fs/btrfs', folderName: 'the-file-system', },);
 ```
 */
export async function readFileSystem({
  tree,
  root,
  folderName,
}: Readonly<{
  tree: TreeReader;
  root: string;
  folderName: string;
}>): Promise<Found<FileSystemReading>> {
  /**
   The folder holding this file system's device folders.
   */
  const devinfo = `${root}/${folderName}/${BTRFS_DEVINFO_FOLDER}`;
  /**
   This file system's device folders, when the folder is a file system.
   */
  const devices = await tree.list(devinfo,);
  if (!devices.found) {
    // A folder without devinfo is what the kernel creates beside the per-file-system folders: the
    // features group, and debug with CONFIG_BTRFS_DEBUG. A refused listing is not that; it is an
    // unreadable file system and is reported as one.
    if (devices.denied !== true) return NOT_FOUND;
    return found({
      key: fileSystemKey(folderName,),
      unreadable: 'the file system\'s devinfo folder refused this account the read',
    },);
  }
  /**
   The opaque key this file system's snapshot is stored under.
   */
  const key = fileSystemKey(folderName,);
  /**
   The non-zero error lines gathered so far.
   */
  const rows: string[] = [];
  for (const device of devices.value) {
    if (!device.isDirectory) continue;
    /**
     This device's error counter file, named without the file system's private folder.
     */
    const relative = `${BTRFS_DEVINFO_FOLDER}/${device.name}/${BTRFS_ERROR_STATS_FILE}`;
    /**
     The file's text, or the absence when it cannot be read.
     */
    /* oxlint-disable-next-line eslint/no-await-in-loop -- one device at a time, in the kernel's own order, so the first unreadable device names itself before a later read could hide it. */
    const read = await tree.read(`${devinfo}/${device.name}/${BTRFS_ERROR_STATS_FILE}`,);
    if (!read.found) {
      return found({
        key,
        unreadable: read.denied === true
          ? `the file system's ${relative} refused this account the read`
          : `the file system's ${relative} is not there`,
      },);
    }
    for (const row of nonZeroLines({
      text: read.value,
      relative,
    },)) rows.push(row,);
  }
  return found({
    key,
    nonZero: rows.join('; ',),
  },);
}
