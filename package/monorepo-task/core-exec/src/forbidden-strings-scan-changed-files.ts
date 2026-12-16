/**
 Runs the scanner over the changed files, leaving out the two kinds of tree entry a content scan cannot open.

 A whole-tree run has no changed-entry list and scans everything the scanner's own walk finds. A delta run hands the
 scanner one positional entry per changed file, and says in one line how many entries it left out, by kind, and what
 inspects them instead, so nothing leaves the list silently: a gate that quietly drops entries looks the same as one that
 inspected them.

 `--` ends the option list, because a repository path can begin with a dash and the scanner would read such a word as an
 option.

 @module
 */

import { readFile, } from 'node:fs/promises';

import { runScanner, } from './forbidden-strings-scan-child-processes.ts';
import {
  classifyChangedEntries,
  type ChangedEntry,
  type LeftOutCounts,
  leftOutCounts,
  reachesFileScan,
} from './forbidden-strings-scan-changed-entries.ts';
import {
  diffRecords,
  type RawDiffRecord,
} from './forbidden-strings-scan-raw-records.ts';
import type { ScanStateFiles, } from './forbidden-strings-scan-state-files.ts';

/**
 The line a whole-tree run prints, so the log says why this run scanned everything.
 */
export const WHOLE_TREE_NOTICE = '::notice::No validated scan baseline; scanning the current tree.';

/**
 What the file scan needs: the state files and the checkout.
 */
export type FileScanRequest = {
  /**
   The files this run reads and writes under the runner's temporary folder.
   */
  readonly files: ScanStateFiles;
  /**
   The checkout.
   */
  readonly cwd: string;
  /**
   The scanner arguments that open every call: the builtin baseline and the composed deny-list.
   */
  readonly rulesArguments: readonly string[];
};

/**
 Prints one line on standard output.

 @param line - Text without its line break

 @example
 ```ts
 say({ line: WHOLE_TREE_NOTICE, });
 ```
 */
function say({ line, }: { readonly line: string; },): void {
  process.stdout
    .write(`${line}\n`,);
}

/**
 Runs the scanner over the changed files, or over the whole tree when this run has no baseline.

 @param files - The files this run reads and writes under the runner's temporary folder

 @param cwd - The checkout

 @param rulesArguments - The scanner arguments that open every call

 @returns The scanner's exit status, or 0 when there was nothing to scan

 @example
 ```ts
 const status = await scanChangedFiles({ files, cwd, rulesArguments });
 ```
 */
export async function scanChangedFiles({
  files,
  cwd,
  rulesArguments,
}: FileScanRequest,): Promise<number> {
  if (await wholeTreeMarkerPresent({ files, },)) {
    say({ line: WHOLE_TREE_NOTICE, },);
    return await runScanner({
      args: [
        ...rulesArguments,
        '--all',
      ],
      cwd,
    },);
  }
  /**
   What the changed entries were compared against, as `$(cat ...)` read it.
   */
  const comparison = (await readFile(
    files.comparison,
    'utf8',
  )).trimEnd();
  /**
   Every changed entry of the run, with what kind of entry it is.
   */
  const entries = await classifyChangedEntries({
    records: await readChangedRecords({ files, },),
  },);
  /**
   The entries the file scan hands the scanner, in Git's order.
   */
  const scanned = entries.filter(function reachesTheScanner(entry: ChangedEntry,) {
    return reachesFileScan({ entry, },);
  },);
  /**
   How many entries of each kind left the positional list.
   */
  const leftOut = leftOutCounts({ entries, },);
  /**
   How many entries left the list in all, which is what the line states first.
   */
  const leftOutEntries = leftOut.folderLinks + leftOut.gitlinks;
  if (entries.length === 0) {
    say({
      line: `No changed files in ${comparison}; nothing to scan.`,
    },);
    return 0;
  }
  if (leftOutEntries > 0) {
    say({
      line: leftOutLine({
        listedEntries: entries.length,
        leftOutEntries,
        counts: leftOut,
      },),
    },);
  }
  if (scanned.length === 0) {
    say({
      line: `Every changed entry in ${comparison} is one the scanner cannot open as a file; the next step scans their names and link target texts.`,
    },);
    return 0;
  }
  say({
    line: `Scanning ${String(scanned.length,)} changed file(s) from ${comparison}:`,
  },);
  for (const entry of scanned) {
    say({ line: `  ${entry.path}`, },);
  }
  return await runScanner({
    args: [
      ...rulesArguments,
      '--',
      ...scanned.map(function pathOf(entry: ChangedEntry,) {
        return entry.path;
      },),
    ],
    cwd,
  },);
}

/**
 States how many changed entries left the file scan's list, by kind, and what inspects them instead.

 @param listedEntries - How many changed entries the run listed

 @param leftOutEntries - How many of them are entries a content scan cannot open

 @param counts - The counts by kind

 @returns The whole line the step prints

 @example
 ```ts
 const line = leftOutLine({ listedEntries: 2, leftOutEntries: 1, counts });
 ```
 */
function leftOutLine(
  {
    listedEntries,
    leftOutEntries,
    counts,
  }: {
    readonly listedEntries: number;
    readonly leftOutEntries: number;
    readonly counts: LeftOutCounts;
  },
): string {
  return `Left out ${String(leftOutEntries,)} of ${String(listedEntries,)} changed entries the scanner cannot open as a file: folder links ${String(counts.folderLinks,)}, submodule gitlinks ${String(counts.gitlinks,)}. The next step scans their own names and, for each link, its stored target text. A link to a file, a broken link and an unreadable file stay in the scan; the stored target text of every changed link is scanned there too, ${String(counts.links,)} in all.`;
}

/**
 Whether this run scans the whole tree, which the scope step marked by writing a file.

 @param files - The run's state files

 @returns True when the marker exists

 @example
 ```ts
 const wholeTree = await wholeTreeMarkerPresent({ files });
 ```
 */
export async function wholeTreeMarkerPresent({ files, }: { readonly files: ScanStateFiles; },): Promise<boolean> {
  try {
    await readFile(files.wholeTreeMarker,);
    return true;
  }
  catch (error) {
    if (((typeof error) === 'object') && (error !== null)
      && ('code' in error)
      && (error.code === 'ENOENT'))
      return false;
    throw error;
  }
}

/**
 Reads the raw changed-entry records the scope step wrote.

 @param files - The run's state files

 @returns One record per changed entry

 @example
 ```ts
 const records = await readChangedRecords({ files });
 ```
 */
export async function readChangedRecords({ files, }: { readonly files: ScanStateFiles; },): Promise<readonly RawDiffRecord[]> {
  return diffRecords({ bytes: await readFile(files.changedRaw,), },);
}
