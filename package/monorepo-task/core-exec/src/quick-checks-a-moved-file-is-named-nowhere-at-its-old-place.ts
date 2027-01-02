#!/usr/bin/env node

/**
 The quick check that names every line of code, configuration or BUILD file still naming a moved or deleted tracked file at
 its old place, with the new place beside it.

 It reads the range with one `git diff --raw --find-renames` and the paths tracked at the head with one `git ls-tree`, then
 searches the whole head tree once with `git grep` over every old place at once, so moving many files costs one search. A
 line that means to name an old place carries the marker `names-the-old-place-on-purpose:` with its reason after it. A
 page another person reads today (a Markdown or HTML page) is named as well but does not make the check red.

 Usage:

 ```sh
 SINCE=<base commit> node package/monorepo-task/core-exec/src/quick-checks-a-moved-file-is-named-nowhere-at-its-old-place.ts
 node package/monorepo-task/core-exec/src/quick-checks-a-moved-file-is-named-nowhere-at-its-old-place.ts <base> [head]
 ```

 @module
 */

import {
  fileNameOf,
  folderHolding,
  isAPage,
  leftOut,
  type MovedFile,
  parsedLineOf,
  searchPatternsOf,
  THE_OLD_PLACE_MARKER,
} from './quick-checks-old-places-of-moved-files.ts';
import {
  runProgram,
  type ProgramRequest,
  type ProgramResult,
} from './github-actions-step-support.ts';

//region The words and paths the check reads

/**
 The mode of a link in Git's diff raw header, which names a folder rather than a file.
 */
const LINK_MODE = '120000';

/**
 The exit status `git grep` ends with when it matched no line.
 */
const NO_MATCH_STATUS = 1;

/**
 The place of the range's base commit among the program's arguments after its name.
 */
const BASE_ARGUMENT_INDEX = 2;

/**
 The place of the range's head commit among the program's arguments after its name.
 */
const HEAD_ARGUMENT_INDEX = 3;

/**
 The place of the status word in Git's diff raw header once its colon is dropped.
 */
const STATUS_WORD_INDEX = 4;

//endregion The words and paths the check reads

//region Reading the range with Git

/**
 Runs one Git command in the repository root and answers its standard output, or throws a sentence naming the command
 that failed.

 @param root - the repository root the command runs in

 @param run - the program runner

 @param args - the arguments after `git`

 @returns standard output

 @throws Error when Git could not start or failed

 @example
 ```ts
 await gitOutputOf({ root, run: runProgram, args: ['ls-tree', '-r', '--name-only', '-z', 'HEAD'] });
 ```
 */
async function gitOutputOf({
  root,
  run,
  args,
}: {
  readonly root: string;
  readonly run: (request: ProgramRequest,) => Promise<ProgramResult>;
  readonly args: readonly string[];
},): Promise<string> {
  /**
   What Git answered.
   */
  const answer = await run({
    file: 'git',
    args,
    cwd: root,
    captureStdout: true,
    captureStderr: true,
    reportStartFailure: false,
  },);
  /**
   The command line the sentences name.
   */
  const line = `git ${args.join(' ',)}`;
  if (answer.startErrorCode !== undefined) throw new Error(`${line} did not start: ${answer.startErrorCode}`,);
  if (answer.status !== 0) {
    /**
     What Git wrote to standard error.
     */
    const standardError = answer.stderr;
    throw new Error(`${line} failed: ${standardError.trim()}`,);
  }
  return answer.stdout;
}

/**
 Every tracked file the range moved or deleted, read with one `git diff --raw --find-renames`.

 @param root - the repository root

 @param run - the program runner

 @param base - the commit the range starts after

 @param head - the commit the range ends at

 @returns each moved file and each deleted file

 @throws Error when Git cannot read the range

 @example
 ```ts
 await movedFilesOf({ root, run: runProgram, base, head });
 ```
 */
async function movedFilesOf({
  root,
  run,
  base,
  head,
}: {
  readonly root: string;
  readonly run: (request: ProgramRequest,) => Promise<ProgramResult>;
  readonly base: string;
  readonly head: string;
},): Promise<readonly MovedFile[]> {
  /**
   What Git wrote about the range.
   */
  const output = await gitOutputOf({
    root,
    run,
    args: [
      'diff',
      '--raw',
      '-z',
      '--find-renames',
      base,
      head,
    ],
  },);
  /**
   Each field of the NUL-separated answer: a header, then one path, or two for a rename or a copy.
   */
  const fields = output.split('\0',);
  /**
   Each moved or deleted file read so far.
   */
  const moved: MovedFile[] = [];
  for (let at = 0; at < fields.length;) {
    /**
     The header of that entry.
     */
    const header = fields[at] ?? '';
    at += 1;
    if (!header.startsWith(':',)) continue;
    // `:<old mode> <new mode> <old object> <new object> <status>`
    /**
     The header without its leading colon.
     */
    const headerText = header.slice(1,);
    /**
     The words of that header between its spaces.
     */
    const headerParts = headerText.split(' ',);
    /**
     The mode the old entry had.
     */
    const oldMode = headerParts[0] ?? '';
    /**
     The status word of that header.
     */
    const statusWord = headerParts[STATUS_WORD_INDEX] ?? '';
    /**
     The letter of the entry's status.
     */
    const kind = statusWord.charAt(0,);
    /**
     How many paths follow this header.
     */
    const pathCount = ((kind === 'R') || (kind === 'C')) ? 2 : 1;
    /**
     The old path of that entry.
     */
    const oldPath = fields[at] ?? '';
    at += pathCount;
    if (oldPath === '') continue;
    if (kind === 'D') {
      moved.push({
        oldPath,
        newPath: '',
        isALink: oldMode === LINK_MODE,
      },);
      continue;
    }
    if (kind !== 'R') continue;
    moved.push({
      oldPath,
      newPath: fields[at - 1] ?? '',
      isALink: oldMode === LINK_MODE,
    },);
  }
  return moved;
}

/**
 The paths tracked at the head commit.

 @param root - the repository root

 @param run - the program runner

 @param head - the commit the range ends at

 @returns each tracked path

 @throws Error when Git cannot list the tree

 @example
 ```ts
 const tracked = await trackedPathsOf({ root, run: runProgram, head });
 ```
 */
async function trackedPathsOf({
  root,
  run,
  head,
}: {
  readonly root: string;
  readonly run: (request: ProgramRequest,) => Promise<ProgramResult>;
  readonly head: string;
},): Promise<readonly string[]> {
  /**
   What Git wrote about the head tree.
   */
  const output = await gitOutputOf({
    root,
    run,
    args: [
      'ls-tree',
      '-r',
      '--name-only',
      '-z',
      head,
    ],
  },);
  /**
   Each field of the NUL-separated answer.
   */
  const fields = output.split('\0',);
  return fields.filter(function hasText(path: string,): boolean {
    return path !== '';
  },);
}

//endregion Reading the range with Git

//region The check

/**
 Names every line of code, configuration or BUILD file still naming a moved or deleted tracked file at its old place, with
 the new place beside it.

 Pages another person reads today are named as well and do not make the check red. Lines the range leaves out (records of
 past moments, fixtures, generated files) and lines carrying the marker with a reason are counted as not worth naming.

 @param root - the repository root

 @param base - the commit the range starts after

 @param head - the commit the range ends at

 @param runProgram - the program runner

 @returns whether any line failed the check, the lines it names and how many lines were not worth naming

 @throws Error when Git cannot read the range, the head tree or the search

 @example
 ```ts
 await checkNothingNamesAMovedFileAtItsOldPlace({ root, base, head, runProgram });
 ```
 */
export async function checkNothingNamesAMovedFileAtItsOldPlace({
  root,
  base,
  head,
  runProgram: run,
}: {
  readonly root: string;
  readonly base: string;
  readonly head: string;
  readonly runProgram: (request: ProgramRequest,) => Promise<ProgramResult>;
},): Promise<{
  readonly failed: boolean;
  readonly reasons: readonly string[];
  readonly notWorthNaming: number;
}> {
  /**
   The files the range moved or deleted.
   */
  const moved = await movedFilesOf({
    root,
    run,
    base,
    head,
  },);
  if (moved.length === 0) {
    return {
      failed: false,
      reasons: [],
      notWorthNaming: 0,
    };
  }
  /**
   The paths tracked at the head commit.
   */
  const trackedPaths = await trackedPathsOf({
    root,
    run,
    head,
  },);
  /**
   Every search string with the old place it names.
   */
  const patterns = searchPatternsOf({
    moved,
    trackedPaths,
  },);
  if (patterns.size === 0) {
    return {
      failed: false,
      reasons: [],
      notWorthNaming: 0,
    };
  }
  /**
   The search strings, the longest first, so a line naming the whole old path is reported as that path.
   */
  const foundPatterns = [...patterns.keys(),];
  /**
   The search strings, the longest first, so a line naming the whole old path is reported as that path.
   */
  const ordered = foundPatterns.toSorted(function longestFirst(
    left,
    right,
  ) {
    return right.length - left.length;
  },);
  /**
   What the one search over the head tree answered.
   */
  const answer = await run({
    file: 'git',
    args: [
      'grep',
      '--line-number',
      '--fixed-strings',
      '-f',
      '-',
      head,
      '--',
    ],
    input: `${ordered.join('\n',)}\n`,
    cwd: root,
    captureStdout: true,
    captureStderr: true,
    reportStartFailure: false,
  },);
  if (answer.startErrorCode !== undefined) throw new Error(`git grep did not start: ${answer.startErrorCode}`,);
  if ((answer.status !== 0) && (answer.status !== NO_MATCH_STATUS)) {
    /**
     What Git wrote to standard error.
     */
    const standardError = answer.stderr;
    throw new Error(`git grep failed: ${standardError.trim()}`,);
  }
  /**
   The lines the check names.
   */
  const reasons: string[] = [];
  /**
   What the search found so far.
   */
  const tally = {
    failed: false,
    notWorthNaming: 0,
  };
  /**
   What Git wrote before each path of its answer.
   */
  const treePrefix = `${head}:`;
  /**
   What Git wrote to standard output.
   */
  const standardOutput = answer.stdout;
  /**
   Each line of the search answer.
   */
  const answerLines = standardOutput.split('\n',);
  for (const rawLine of answerLines) {
    if (rawLine === '') continue;
    /**
     Whether the line carries the tree name Git wrote before it.
     */
    const startsWithTree = rawLine.startsWith(treePrefix,);
    /**
     The line without the tree name.
     */
    const withoutTree = rawLine.slice(treePrefix.length,);
    /**
     The answer line after the tree name Git wrote before it.
     */
    const rest = startsWithTree ? withoutTree : rawLine;
    /**
     The parts of that numbered line.
     */
    const parsed = parsedLineOf(rest,);
    if (!parsed.present) continue;
    /**
     The numbered line Git found.
     */
    const lineFound = parsed.value;
    /**
     The text of that line.
     */
    const { text, } = lineFound;
    /**
     The path of the file holding that line.
     */
    const { path, } = lineFound;
    /**
     The longest search string this line holds, if it holds one.
     */
    const matched = ordered.find(function isInLine(pattern: string,): boolean {
      return text.includes(pattern,);
    },);
    if (matched === undefined) continue;
    /**
     The old place that string names.
     */
    const place = patterns.get(matched,);
    if (place === undefined) continue;
    if (leftOut(path,)) {
      tally.notWorthNaming += 1;
      continue;
    }
    /**
     Where the marker stands in the line, or -1 when it carries none.
     */
    const markerAt = text.indexOf(THE_OLD_PLACE_MARKER,);
    /**
     The text after the marker.
     */
    const afterMarker = text.slice(markerAt + THE_OLD_PLACE_MARKER.length,);
    if ((markerAt !== (-1)) && (afterMarker.trim() !== '')) {
      tally.notWorthNaming += 1;
      continue;
    }
    if (matched.startsWith("'",) || matched.startsWith('"',)) {
      /**
       The folder of the file holding the line.
       */
      const folder = folderHolding(path,);
      /**
       The file name the old place held.
       */
      const oldFileName = fileNameOf(place.oldPath,);
      /**
       The path a bare quoted name would mean in that folder.
       */
      const neighbour = folder === '' ? oldFileName : `${folder}/${oldFileName}`;
      if (trackedPaths.includes(neighbour,)) continue;
    }
    /**
     The words after the old path.
     */
    const placed = place.newPath === '' ? 'which was deleted' : `which is now ${place.newPath}`;
    /**
     What the line must say when its marker carries no reason.
     */
    const missingReason = markerAt === (-1) ? '' : `; the marker ${THE_OLD_PLACE_MARKER} needs a reason after it`;
    /**
     The old path the line names.
     */
    const { oldPath, } = place;
    /**
     The sentence naming the line and the old place.
     */
    const sentence = `${path}:${String(lineFound.lineNumber,)}: names ${oldPath}, ${placed}${missingReason}`;
    if (isAPage(path,)) {
      reasons.push(`page ${sentence}`,);
      continue;
    }
    tally.failed = true;
    reasons.push(sentence,);
  }
  return {
    failed: tally.failed,
    reasons,
    notWorthNaming: tally.notWorthNaming,
  };
}

//endregion The check

//region The command line entry

/**
 Runs the check in the checkout this process works in and prints what it names.

 @example
 ```ts
 await main();
 ```
 */
async function main(): Promise<void> {
  /**
   What this process was given as its environment.
   */
  const environment = process.env;
  /**
   The commit the given argument names, when it names one.
   */
  const baseArgument = process.argv[BASE_ARGUMENT_INDEX];
  /**
   The commit `SINCE` names, when the quick-checks command set it.
   */
  const since = environment.SINCE;
  /**
   The commit the range starts after.
   */
  /**
   The commit the base argument or \`SINCE\` names, when either names one.
   */
  const given = baseArgument ?? since;
  /**
   The commit the range starts after.
   */
  const base = given ?? '';
  if (base === '') throw new Error('SINCE or the first argument must name the commit the range starts after',);
  /**
   The commit the range ends at: the second argument, or `HEAD`.
   */
  const head = process.argv[HEAD_ARGUMENT_INDEX] ?? 'HEAD';
  /**
   What the check found.
   */
  const outcome = await checkNothingNamesAMovedFileAtItsOldPlace({
    root: process.cwd(),
    base,
    head,
    runProgram,
  },);
  for (const reason of outcome.reasons) console.log(reason,);
  console.log(`${String(outcome.notWorthNaming,)} lines were not worth naming`,);
  if (outcome.failed) process.exitCode = 1;
}

//endregion The command line entry

if (import.meta.main) {
  try {
    await main();
  }
  catch (error) {
    console.error(`quick check a moved file's old place: ${String(error,)}`,);
    process.exitCode = 1;
  }
}
