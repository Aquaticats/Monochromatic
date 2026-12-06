/**
 Which changed entries reach the scanner's positional list, and which are set aside for the last step instead.

 A content scan opens every positional path as a file, and two kinds of tree entry cannot be opened that way: a tracked
 link to a folder, which the scanner's read follows and fails with `Is a directory (os error 21)`, and a submodule
 gitlink, whose path is a folder or absent. The scanner's own `--all` walk leaves both out of its scan already (a link is
 never descended and a gitlink is never opened), and this program leaves them out of the positional list the same way, so
 both arms inspect the same kinds of entry.

 Every other entry stays in the list: a link to a file, a broken link and a regular file the scanner cannot open are all
 still handed over, because something inspectable may sit behind them and a gate must not pass silently on a file it could
 not inspect.

 @module
 */

import { stat, } from 'node:fs/promises';
import { join, } from 'node:path';

import type { RawDiffRecord, } from './forbidden-strings-scan-raw-records.ts';

/**
 The mode Git records for a symbolic link, `120000` in a tree listing.
 */
export const LINK_MODE = '120000';

/**
 The mode Git records for a submodule entry, called a gitlink, `160000` in a tree listing.
 */
export const GITLINK_MODE = '160000';

/**
 Error codes that make a file test answer false rather than fail, as `[ -d ]` does: nothing there, a parent that is not a
 folder, no permission to look, or a loop of links.
 */
const ABSENT_CODES: ReadonlySet<string> = new Set([
  'ENOENT',
  'ENOTDIR',
  'EACCES',
  'ELOOP',
]);

/**
 What one changed entry is, in the terms the scan acts on.
 */
export type ChangedEntryKind =
  /**
   An entry the file scan opens as a file: a regular file, or a link whose target it reads through.
   */
  | 'scanned-file'
  /**
   A tracked link whose target is a folder, which a content scan cannot open.
   */
  | 'folder-link'
  /**
   A tracked link to a file or a broken link, which the file scan keeps and reads through.
   */
  | 'link'
  /**
   A submodule entry, which has no content of this repository behind it.
   */
  | 'gitlink';

/**
 One changed entry, with what the scan decided about it.
 */
export type ChangedEntry = {
  /**
   The entry's path, as Git printed it.
   */
  readonly path: string;
  /**
   The entry's mode in the tree being compared to.
   */
  readonly newMode: string;
  /**
   The object the entry names in that tree.
   */
  readonly newObject: string;
  /**
   What the entry is, which decides where it goes.
   */
  readonly kind: ChangedEntryKind;
};

/**
 Whether a failed lookup only means the answer is no.

 @param error - What the lookup threw

 @returns True for the error codes a shell file test reads as false

 @example
 ```ts
 const absent = meansNo({ error, }); // true for ENOENT
 ```
 */
function meansNo({ error, }: { readonly error: unknown; },): boolean {
  return ((typeof error) === 'object') && (error !== null) && ('code' in error)
    && ((typeof error.code) === 'string') && ABSENT_CODES.has(error.code,);
}

/**
 Whether a path resolves to a folder, following links as `[ -d ]` does.

 The answer decides one thing only: whether a tracked link is a link to a folder. A link to a file, a broken link and a
 link that cannot be looked at all answer false, which keeps them in the file scan.

 @param path - The path to look at, relative to the checkout the program runs in

 @returns True when the path names a folder

 @example
 ```ts
 const folder = await namesFolder({ path: 'consumer/uses/base', }); // true for a link to a folder
 ```
 */
export async function namesFolder({ path, }: { readonly path: string; },): Promise<boolean> {
  try {
    /**
     What the path is on disk, with the link followed, which is what `-d` asks the shell for.
     */
    const facts = await stat(
      join(
        '.',
        path,
      ),
    );
    return facts.isDirectory();
  }
  catch (error) {
    if (meansNo({ error, },))
      return false;
    throw error;
  }
}

/**
 Decides what kind of entry one changed record is.

 @param record - The record, holding the entry's new mode, new object and path

 @returns The entry, with its kind

 @example
 ```ts
 const entry = await classifyChangedEntry({ record, });
 ```
 */
async function classifyChangedEntry({ record, }: { readonly record: RawDiffRecord; },): Promise<ChangedEntry> {
  /**
   The entry as every record starts out: a file the scan opens, which is what most changed entries are.
   */
  const entry: ChangedEntry = {
    path: record.path,
    newMode: record.newMode,
    newObject: record.newObject,
    kind: 'scanned-file',
  };
  if (record.newMode === GITLINK_MODE)
    return { ...entry, kind: 'gitlink', };
  if (record.newMode === LINK_MODE) {
    /**
     Whether the link points at a folder, the one thing that takes it out of the file scan.
     */
    const pointsAtFolder = await namesFolder({ path: record.path, },);
    return { ...entry, kind: pointsAtFolder ? 'folder-link' : 'link', };
  }
  return entry;
}

/**
 Decides what kind of entry each changed record is.

 @param records - The raw changed-entry records, in Git's order

 @returns One entry per record, with its kind, in the same order

 @example
 ```ts
 const entries = await classifyChangedEntries({ records, });
 ```
 */
export async function classifyChangedEntries({ records, }: { readonly records: readonly RawDiffRecord[]; },): Promise<readonly ChangedEntry[]> {
  /**
   One entry per record, in the list's order, so the scanner's positional list keeps Git's order.
   */
  const entries: ChangedEntry[] = [];
  for (const record of records)
    entries.push(await classifyChangedEntry({ record, },),);
  return entries;
}

/**
 Whether a changed entry reaches the scanner's positional list.

 @param entry - One changed entry

 @returns True for a file, a link to a file and a broken link, and false for a folder link and a gitlink

 @example
 ```ts
 const scanned = reachesFileScan({ entry, });
 ```
 */
export function reachesFileScan({ entry, }: { readonly entry: ChangedEntry; },): boolean {
  return (entry.kind === 'scanned-file') || (entry.kind === 'link');
}

/**
 How many changed entries the file scan left out, by kind, for the step's own line.

 @param entries - Every changed entry of the run

 @returns The counts the left-out line states

 @example
 ```ts
 const counts = leftOutCounts({ entries, });
 ```
 */
export function leftOutCounts({ entries, }: { readonly entries: readonly ChangedEntry[]; },): LeftOutCounts {
  return {
    folderLinks: entries.filter(function isFolderLink(entry: ChangedEntry,) {
      return entry.kind === 'folder-link';
    },).length,
    gitlinks: entries.filter(function isGitlink(entry: ChangedEntry,) {
      return entry.kind === 'gitlink';
    },).length,
    links: entries.filter(function isLink(entry: ChangedEntry,) {
      return entry.kind === 'link';
    },).length,
  };
}

/**
 The left-out counts the file scan states, one per kind of entry a content scan cannot reach.
 */
export type LeftOutCounts = {
  /**
   How many tracked links to a folder left the list.
   */
  readonly folderLinks: number;
  /**
   How many submodule gitlinks left the list.
   */
  readonly gitlinks: number;
  /**
   How many tracked links to a file the list kept, whose stored target text the last step scans as well.
   */
  readonly links: number;
};
