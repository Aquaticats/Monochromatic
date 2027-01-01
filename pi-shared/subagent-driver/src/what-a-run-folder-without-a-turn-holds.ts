/**
 The sentences a check of a start after a merge to this package's source refuses with, each naming the file it read and what that file
 held: a summary whose reason names a start that never took a prompt, a feed with no turn of Pi's, a folder holding only the launcher's
 note, and the launcher's own last line.

 These are the states the merge `8a5b19f582` left thirty-two starts in on 2026-11-30: the launcher wrote a note into the run folder, and
 the driver refused the folder the note made, so no feed and no summary followed and the session's starter took that folder for a start.

 @module
 */

import { stat, } from 'node:fs/promises';
import { join, } from 'node:path';
import { linesOfAStartThatEndedWithoutARun, } from './a-start-that-ended-without-a-run.ts';
import { RUN_FEED_FILE_NAME, } from './names-in-a-run-folder.ts';
import { SUMMARY_FILE_NAME, } from './newest-finished-run-of-a-name.ts';
import {
  isRecord,
  textOf,
} from './read-pi-fields.ts';
import { readOrdinaryFile, } from './read-ordinary-file.ts';

//region Constants

/**
 The feed record a turn of Pi's begins with, which is what says Pi took the prompt and started working.
 */
export const TURN_START_KIND = 'turn_start';

/**
 How many of a run folder's entries a refusal names, which is what a reader acts on; the rest are counted.
 */
const NAMED_ENTRIES = 3;

/**
 How many of a feed's records a refusal names, when none of them is a turn.
 */
const NAMED_RECORDS = 5;

/**
 The file a start that ended without a run leaves, which a refusal quotes when it is there.
 */
const A_START_WITHOUT_A_RUN_FILE_NAME = 'start-ended-without-a-run.txt';

/**
 The reasons a summary gives a run that never took a turn, which are refused before its own turn count is read: each names a start
 that ended before Pi worked, so no round started.
 */
export const END_REASONS_OF_A_FAILED_START: ReadonlySet<string> = new Set<string>([
  'pi-exited-before-prompt',
  'prompt-rejected',
  'compaction-failed',
  'masking-not-armed',
]);

//endregion Constants

//region Naming what a folder holds

/**
 Names a few of a folder's entries and counts the rest.

 @param entries - the names the folder holds

 @returns the names, and how many more there are

 @example
 ```ts
 const named = namedEntriesOf(['feed.jsonl',],);
 ```
 */
function namedEntriesOf(entries: readonly string[],): string {
  /**
   The names a reader acts on first.
   */
  const named = entries.slice(
    0,
    NAMED_ENTRIES,
  )
    .join(', ',);
  return (entries.length > NAMED_ENTRIES)
    ? `${named}, and ${String(entries.length - NAMED_ENTRIES,)} more`
    : named;
}

/**
 Reads a file's first non-empty line, which is what a refusal quotes of a note.

 @param file - the file to read

 @returns its first line, or nothing when it holds none

 @example
 ```ts
 const first = await firstLineOf('/runs/a-1/pi-plugins-refresh.txt',);
 ```
 */
export async function firstLineOf(file: string,): Promise<string> {
  return (await readOrdinaryFile(file,)).split('\n',)
    .map(function withoutTrailingSpace(line,) {
      return line.trim();
    },)
    .find(function isALine(line,) {
      return line !== '';
    },)
    ?? '';
}

//endregion Naming what a folder holds

//region What each file a folder can hold says

/**
 What a summary says about a start that never took a turn: the refusal it earns, or that Pi took a turn.
 */
export type ASummaryOfAFailedStart =
  | { readonly refusal: string }
    | { readonly aTurnWasTaken: true };

/**
 Says what a summary whose start never took a turn holds, naming the file and what it held.

 @param summaryFile - the run folder's summary

 @param summary - the summary as parsed

 @returns the refusal, or that Pi took a turn

 @example
 ```ts
 const refusal = whatASummaryOfAFailedStartHolds({ summaryFile: '/runs/a-1/summary.json', summary: { endReason: 'pi-exited-before-prompt', turns: 0 }, },);
 ```
 */
export function whatASummaryOfAFailedStartHolds({
  summaryFile,
  summary,
}: {
  readonly summaryFile: string;
  readonly summary: unknown;
},): ASummaryOfAFailedStart {
  if (!isRecord(summary,)) {
    return { refusal: `${summaryFile} holds no object this check can read, so no round started`, };
  }
  /**
   The reason the summary names.
   */
  const endReason = textOf(summary.endReason,);
  /**
   How many turns it counts.
   */
  const turns = ((typeof summary.turns) === 'number') ? summary.turns : 0;
  if (endReason === '') {
    return { refusal: `${summaryFile} names no endReason, so no round started`, };
  }
  if (END_REASONS_OF_A_FAILED_START.has(endReason,)) {
    return { refusal: `${summaryFile} holds endReason "${endReason}" over ${String(turns,)} turn(s), which names a start that never took the prompt, so no round started`, };
  }
  if (turns < 1) {
    return { refusal: `${summaryFile} holds endReason "${endReason}" over 0 turns, so Pi took no turn and no round started`, };
  }
  return { aTurnWasTaken: true, };
}

/**
 Says what a feed that holds no turn of Pi's holds, naming the file and the records in it.

 @param feedFile - the run folder's feed

 @param text - the feed's whole text

 @returns the refusal

 @example
 ```ts
 const refusal = whatAFeedWithoutATurnHolds({ feedFile: '/runs/a-1/feed.jsonl', text: '', },);
 ```
 */
export function whatAFeedWithoutATurnHolds({
  feedFile,
  text,
}: {
  readonly feedFile: string;
  readonly text: string;
},): string {
  /**
   Every line of the feed that holds anything.
   */
  const lines = text.split('\n',)
    .filter(function isALine(line,) {
      return line.trim() !== '';
    },);
  /**
   The kinds those lines name, which is what a reader learns from a feed of a start that never worked.
   */
  const kinds = lines.map(function kindOf(line,) {
    try {
      /**
       The record the line holds, of Pi's own or of the driver's.
       */
      const record: unknown = JSON.parse(line,);
      return isRecord(record,) ? textOf(record.kind,) : '';
    }
    catch (error) {
      // A line that is not JSON is no record of the run's feed, and the kinds a reader learns are the records it does hold.
      if (!(error instanceof SyntaxError)) {
        throw error;
      }
      return '';
    }
  },)
    .filter(function isAKind(kind,) {
      return kind !== '';
    },);
  /**
   The kinds a refusal names, and how many more there are.
   */
  const named = kinds.slice(
    0,
    NAMED_RECORDS,
  )
    .join(', ',);
  /**
   The kinds, with the rest counted.
   */
  const held = (kinds.length > NAMED_RECORDS)
    ? `${named}, and ${String(kinds.length - NAMED_RECORDS,)} more`
    : named;
  return (lines.length === 0)
    ? `${feedFile} is empty, so no round started`
    : `${feedFile} holds ${String(lines.length,)} record(s) and none of them is a ${TURN_START_KIND}: ${held}`;
}

/**
 Says what a run folder that holds no summary and no feed holds, naming the file this verdict was read from and what it held.

 @param runFolder - the folder the launcher made for the run

 @param there - whether that folder is there at all

 @param entries - the names it holds

 @returns the refusal

 @example
 ```ts
 const refusal = await whatAFolderWithoutARunHolds({ runFolder: '/runs/a-1', there: true, entries: ['pi-plugins-refresh.txt',], },);
 ```
 */
export async function whatAFolderWithoutARunHolds({
  runFolder,
  there,
  entries,
}: {
  readonly runFolder: string;
  readonly there: boolean;
  readonly entries: readonly string[];
},): Promise<string> {
  if (!there) {
    return `${runFolder} is not there, so the launcher made no run folder and no round started`;
  }
  if (entries.length === 0) {
    return `${runFolder} holds nothing, so the launcher's start made no feed and no summary and no round started in it`;
  }
  /**
   The one entry a reader reads first, which is a note before a folder of the driver's own.
   */
  const named = entries.find(function isANote(entry,) {
    return entry.endsWith('.txt',);
  },) ?? (entries[0] ?? '');
  /**
   The file that entry names.
   */
  const file = join(
    runFolder,
    named,
  );
  /**
   What that entry is, which decides whether it can be read as a note.
   */
  const found = await stat(file,);
  if (!found.isFile()) {
    /**
     What the entry is instead of a note a reader could quote.
     */
    const kind = found.isDirectory() ? 'a folder' : 'not an ordinary file';
    return `${runFolder} holds ${namedEntriesOf(entries,)} and no ${RUN_FEED_FILE_NAME} and no ${SUMMARY_FILE_NAME}, so the driver never wrote a run; ${file} is ${kind}`;
  }
  /**
   What that file held.
   */
  const held = await firstLineOf(file,);
  return `${runFolder} holds ${namedEntriesOf(entries,)} and no ${RUN_FEED_FILE_NAME} and no ${SUMMARY_FILE_NAME}, so the driver never wrote a run; ${file} holds ${((held === '') ? 'nothing' : `"${held}"`)}`;
}

/**
 Says what the line a start that ended without a run left holds, when the folder holds one.

 @param runFolder - the run folder the line is read from

 @param entries - the names the run folder holds

 @returns the clause, or nothing when the start left no line

 @example
 ```ts
 const clause = await startEndedWithoutARunClause({ runFolder: '/runs/a-1', entries: ['start-ended-without-a-run.txt',], },);
 ```
 */
export async function startEndedWithoutARunClause({
  runFolder,
  entries,
}: {
  readonly runFolder: string;
  readonly entries: readonly string[];
},): Promise<string> {
  if (!entries.includes(A_START_WITHOUT_A_RUN_FILE_NAME,)) {
    return '';
  }
  /**
   The first line that start left, which names the wait that ended it.
   */
  const [first,] = await linesOfAStartThatEndedWithoutARun({ runFolder, },);
  return (first === undefined) ? '' : `. The line the start left says: ${first}`;
}

/**
 Says what the launcher's own output ended with, which a refusal of a folder that is not there carries.

 @param launcherOutputFile - the file the launcher's output went to, when the caller kept one

 @returns the clause, or nothing when the caller kept no file

 @example
 ```ts
 const clause = await launcherOutputClause({ launcherOutputFile: '/scratch/launcher.log', },);
 ```
 */
export async function launcherOutputClause({ launcherOutputFile, }: {
  readonly launcherOutputFile?: string;
},): Promise<string> {
  if (launcherOutputFile === undefined) {
    return '';
  }
  /**
   The last line the launcher printed, which names why its start made nothing.
   */
  const last = (await readOrdinaryFile(launcherOutputFile,)).split('\n',)
    .map(function withoutTrailingSpace(line,) {
      return line.trim();
    },)
    .filter(function isALine(line,) {
      return line !== '';
    },)
    .at(-1,);
  return (last === undefined) ? '' : `; the launcher's own last line was "${last}"`;
}

//endregion What each file a folder can hold says
