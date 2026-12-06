/**
 Writes the list of links and gitlinks the file scan cannot inspect, and hands each one to the scanner under its own name.

 Two kinds of tree entry hold bytes the file scan never reads: a tracked link's stored target text (the `120000` blob) and
 a submodule gitlink, which has no content of its own. `--name-path` scans a file under a logical name and needs one name
 per file, so one list of pairs feeds one scanner call, each finding carrying its `input` index.

 A delta's list comes from the raw changed-entry list the scope step wrote; a whole-tree run has no such list and takes
 every link and gitlink of the index. Each pair is written in the raw-record shape the next step parses, which both arms
 therefore share.

 A link's target text is read from the link's own blob in the tree, the object its record names, and never from the path
 the link points at, so nothing is followed.

 @module
 */

import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  GITLINK_MODE,
  LINK_MODE,
  type ChangedEntry,
} from './forbidden-strings-scan-changed-entries.ts';
import { runScanner, } from './forbidden-strings-scan-child-processes.ts';
import {
  gitOutcome,
  GitCommandError,
} from './forbidden-strings-scan-git-baseline-questions.ts';
import {
  diffRecords,
  indexRecords,
  pairedRecord,
  type RawDiffRecord,
  type RawIndexRecord,
} from './forbidden-strings-scan-raw-records.ts';
import type { ScanStateFiles, } from './forbidden-strings-scan-state-files.ts';
import { wholeTreeMarkerPresent, } from './forbidden-strings-scan-changed-files.ts';

/**
 What the step that writes the pair list needs: the state files and the checkout.
 */
export type ListStepsRequest = {
  /**
   The files this run reads and writes under the runner's temporary folder.
   */
  readonly files: ScanStateFiles;
  /**
   The checkout.
   */
  readonly cwd: string;
};

/**
 What the step that scans the pair list needs: the state files, the checkout and the arguments that open every scanner
 call.
 */
export type LinkStepsRequest = {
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
 say({ line: 'No link or gitlink entry to scan in this run.', });
 ```
 */
function say({ line, }: { readonly line: string; },): void {
  process.stdout
    .write(`${line}\n`,);
}

/**
 Writes every link and gitlink this run must inspect to the pair list the last step reads.

 @param files - The files this run reads and writes under the runner's temporary folder

 @param cwd - The checkout

 @returns 0 when the list was written; the status of a Git failure when the index could not be read

 @example
 ```ts
 const status = await writeLinkAndGitlinkList({ files, cwd });
 ```
 */
export async function writeLinkAndGitlinkList({
  files,
  cwd,
}: ListStepsRequest,): Promise<number> {
  if (await wholeTreeMarkerPresent({ files, },))
    return await listWholeTreeEntries({
      files,
      cwd,
    },);
  return await listChangedEntries({ files, },);
}

/**
 Writes a whole-tree run's links and gitlinks, which come from the index because the run has no changed-entry list.

 @param files - The run's state files

 @param cwd - The checkout

 @returns 0 when the list was written, the status of a Git failure when the index could not be read

 @example
 ```ts
 const status = await listWholeTreeEntries({ files, cwd });
 ```
 */
async function listWholeTreeEntries(
  {
    files,
    cwd,
  }: {
    readonly files: ScanStateFiles;
    readonly cwd: string;
  },
): Promise<number> {
  /**
   What the index listing left behind.
   */
  const outcome = await gitOutcome({
    args: [
      'ls-files',
      '--stage',
      '-z',
    ],
    cwd,
  },);
  if (outcome.status !== 0) {
    process.stderr
      .write(outcome.stderr,);
    return outcome.status;
  }
  /**
   Every entry of the index, with its mode, object and path.
   */
  const entries = indexRecords({ bytes: outcome.stdout, },);
  /**
   The index's links and gitlinks, in the order the index lists them, which is the order their pairs take.
   */
  const paired = entries.filter(function isLinkOrGitlink(entry: RawIndexRecord,) {
    return (entry.mode === LINK_MODE) || (entry.mode === GITLINK_MODE);
  },);
  await writePairList({
    files,
    pairs: paired.map(function pairOf(entry: RawIndexRecord,) {
      return {
        mode: entry.mode,
        object: entry.object,
        path: entry.path,
      };
    },),
  },);
  /**
   How many of the pairs are links and how many are gitlinks, which the arm's line states.
   */
  const counts = countPairs({ modes: paired.map(function modeOf(entry: RawIndexRecord,) {
    return entry.mode;
  },), },);
  say({
    line: `Whole-tree scan: the --all walk leaves link and gitlink entries out, so the next step scans each tracked link and gitlink by its own name and each link by its stored target text: tracked links ${String(counts.links,)}, submodule gitlinks ${String(counts.gitlinks,)}.`,
  },);
  return 0;
}

/**
 Writes a delta's links and gitlinks, which come from the changed-entry list.

 @param files - The run's state files

 @returns 0 when the list was written

 @example
 ```ts
 const status = await listChangedEntries({ files });
 ```
 */
async function listChangedEntries({ files, }: { readonly files: ScanStateFiles; },): Promise<number> {
  /**
   Every changed entry of the run.
   */
  const records = diffRecords({ bytes: await readFile(files.changedRaw,), },);
  /**
   The changed links and gitlinks, in the list's order.
   */
  const paired = records.filter(function isLinkOrGitlink(record: RawDiffRecord,) {
    return (record.newMode === LINK_MODE) || (record.newMode === GITLINK_MODE);
  },);
  await writePairList({
    files,
    pairs: paired.map(function pairOf(record: RawDiffRecord,) {
      return {
        mode: record.newMode,
        object: record.newObject,
        path: record.path,
      };
    },),
  },);
  /**
   How many of the pairs are links and how many are gitlinks, which the line states when there is at least one pair.
   */
  const counts = countPairs({ modes: paired.map(function modeOf(record: RawDiffRecord,) {
    return record.newMode;
  },), },);
  if (paired.length > 0) {
    say({
      line: `Handing the next step every changed link and gitlink: tracked links ${String(counts.links,)}, submodule gitlinks ${String(counts.gitlinks,)}, each by its own name and, for each link, its stored target text.`,
    },);
  }
  return 0;
}

/**
 Counts one pair list's links and gitlinks.

 @param modes - The mode of each pair, in order

 @returns How many pairs are links and how many are gitlinks

 @example
 ```ts
 const counts = countPairs({ modes: ['120000', '160000',], }); // { links: 1, gitlinks: 1 }
 ```
 */
function countPairs({ modes, }: { readonly modes: readonly string[]; },): PairCounts {
  return {
    links: modes.filter(function isLink(mode: string,) {
      return mode === LINK_MODE;
    },)
      .length,
    gitlinks: modes.filter(function isGitlink(mode: string,) {
      return mode === GITLINK_MODE;
    },)
      .length,
  };
}

/**
 How many of one list's pairs are links and how many are gitlinks.
 */
export type PairCounts = {
  /**
   How many pairs are tracked links.
   */
  readonly links: number;
  /**
   How many pairs are submodule gitlinks.
   */
  readonly gitlinks: number;
};

/**
 Writes the pair list, replacing any list a previous attempt of the same run left.

 @param files - The run's state files

 @param pairs - The mode, object and path of each entry to inspect

 @example
 ```ts
 await writePairList({ files, pairs });
 ```
 */
async function writePairList(
  {
    files,
    pairs,
  }: {
    readonly files: ScanStateFiles;
    readonly pairs: readonly PairedEntry[];
  },
): Promise<void> {
  /**
   The whole list as one text, in the pair shape the last step parses.
   */
  const text = pairs.map(function recordOf(pair: PairedEntry,) {
    return pairedRecord(pair,);
  },)
    .join('',);
  await writeFile(
    files.linkAndGitlinkRaw,
    text,
    'utf8',
  );
}

/**
 One link or gitlink as the list file carries it: the mode, the object and the path.
 */
export type PairedEntry = {
  /**
   The entry's tree mode, `120000` for a link and `160000` for a gitlink.
   */
  readonly mode: string;
  /**
   The object the entry names, which is the blob holding a link's stored target text.
   */
  readonly object: string;
  /**
   The entry's path.
   */
  readonly path: string;
};

/**
 Hands every entry of the pair list to the scanner under its own name, with its stored target text or an empty file.

 @param files - The files this run reads and writes under the runner's temporary folder

 @param cwd - The checkout

 @param rulesArguments - The scanner arguments that open every call

 @returns The scanner's exit status, or 0 when this run has no link or gitlink to inspect

 @example
 ```ts
 const status = await scanLinkAndGitlinkEntries({ files, cwd, rulesArguments });
 ```
 */
export async function scanLinkAndGitlinkEntries({
  files,
  cwd,
  rulesArguments,
}: LinkStepsRequest,): Promise<number> {
  /**
   The pair list's own bytes, whose size decides whether this run has anything to inspect.
   */
  const listBytes = await readPairList({ files, },);
  if (listBytes.length === 0) {
    say({ line: 'No link or gitlink entry to scan in this run.', },);
    return 0;
  }
  /**
   Every pair of the list, in the order it wrote them.
   */
  const pairs = diffRecords({ bytes: listBytes, },);
  /**
   The folder the materialized target texts go in, and the one empty file a gitlink is scanned with.
   */
  const materialized = files.linkTargetTextFolder;
  /**
   The empty file a gitlink's name is scanned with, written once for the whole call.
   */
  const emptyText = join(
    materialized,
    'empty-text',
  );
  await mkdir(
    materialized,
    { recursive: true, },
  );
  await writeFile(
    emptyText,
    '',
  );
  /**
   One pair's two arguments: the entry's own name for the scanner, and the file it scans as that name's content.
   */
  const argumentsPerPair = await Promise.all(pairs.map(function pairArguments(
    pair: RawDiffRecord,
    index: number,
  ) {
    return pairArgumentsFor({
      pair,
      index,
      materialized,
      emptyText,
      cwd,
    },);
  },),);
  /**
   One `--name-path` argument per entry, in pair order.
   */
  const namePaths = argumentsPerPair.flatMap(function namesOf(pair: PairArguments,) {
    return pair.namePaths;
  },);
  /**
   One positional input per entry, in the same order: a link's stored target text, or the empty file.
   */
  const inputs = argumentsPerPair.map(function inputOf(pair: PairArguments,) {
    return pair.input;
  },);
  say({
    line: `Scanning ${String(inputs.length,)} link and gitlink entries: each one by its own name, and each link by its stored target text:`,
  },);
  return await runScanner({
    args: [
      ...rulesArguments,
      ...namePaths,
      '--',
      ...inputs,
    ],
    cwd,
  },);
}

/**
 One pair's arguments for the scanner call: the entry's own name, and the file its content is read from.
 */
type PairArguments = {
  /**
   The `--name-path` argument and the entry's path, in the order the scanner reads them.
   */
  readonly namePaths: readonly string[];
  /**
   The positional input holding the entry's content: a link's stored target text, or the empty file a gitlink is scanned
   with.
   */
  readonly input: string;
};

/**
 Reads the pair list a run's link step wrote, treating a missing list as an empty one.

 A run whose scope step failed writes no list, and the runner still runs this step, so an absent file means this run has
 nothing to inspect rather than a failure of its own.

 @param files - The run's state files

 @returns The list's bytes, empty when the file is absent

 @example
 ```ts
 const listBytes = await readPairList({ files });
 ```
 */
async function readPairList({ files, }: { readonly files: ScanStateFiles; },): Promise<Buffer> {
  try {
    return await readFile(files.linkAndGitlinkRaw,);
  }
  catch (error) {
    if (((typeof error) === 'object') && (error !== null)
      && ('code' in error)
      && (error.code === 'ENOENT'))
      return Buffer.alloc(0,);
    throw error;
  }
}

/**
 Reads one pair's content and builds its two scanner arguments.

 @param pair - The entry's record, holding its mode, object and path

 @param index - The pair's place in the list, which names the file a link's target text is written to

 @param materialized - The folder the target texts go in

 @param emptyText - The empty file a gitlink is scanned with

 @param cwd - The checkout

 @returns The entry's name arguments and its positional input

 @throws {@link GitCommandError} When a link's blob cannot be read

 @example
 ```ts
 const pairArguments = await pairArgumentsFor({ pair, index, materialized, emptyText, cwd });
 ```
 */
async function pairArgumentsFor(
  {
    pair,
    index,
    materialized,
    emptyText,
    cwd,
  }: {
    readonly pair: RawDiffRecord;
    readonly index: number;
    readonly materialized: string;
    readonly emptyText: string;
    readonly cwd: string;
  },
): Promise<PairArguments> {
  return {
    namePaths: [
      '--name-path',
      pair.path,
    ],
    input: (pair.newMode === LINK_MODE)
      ? await writeStoredTargetText({
        materialized,
        index,
        object: pair.newObject,
        cwd,
      },)
      : emptyText,
  };
}

/**
 Writes one link's stored target text to its own file, read from the link's own blob in the tree.

 @param materialized - The folder the target texts go in

 @param index - The pair's index, which names the file

 @param object - The blob the link's record names

 @param cwd - The checkout

 @returns The path of the file holding that target text

 @throws {@link GitCommandError} When the blob cannot be read, so a shallow checkout fails loudly instead of skipping

 @example
 ```ts
 const input = await writeStoredTargetText({ materialized, index: 0, object, cwd });
 ```
 */
async function writeStoredTargetText(
  {
    materialized,
    index,
    object,
    cwd,
  }: {
    readonly materialized: string;
    readonly index: number;
    readonly object: string;
    readonly cwd: string;
  },
): Promise<string> {
  /**
   What reading the blob left behind.
   */
  const outcome = await gitOutcome({
    args: [
      'cat-file',
      'blob',
      object,
    ],
    cwd,
  },);
  if (outcome.status !== 0) {
    throw new GitCommandError({
      args: [
        'cat-file',
        'blob',
        object,
      ],
      status: outcome.status,
      stderr: outcome.stderr,
    },);
  }
  /**
   The file this pair's target text is written to, named by its index as the shell step named it.
   */
  const input = join(
    materialized,
    String(index,),
  );
  await writeFile(
    input,
    outcome.stdout,
  );
  return input;
}
