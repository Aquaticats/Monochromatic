/**
 The files one run's `keep/report.md` names, and the move that keeps each of them under `keep/` before the clearing takes everything
 beside it.

 The clearing removes every entry of a run's scratch folder but `keep/` (`./scratch-folder-of-a-run.ts`), and the rules every brief
 carries tell a run to put the logs and the measurements a reader of its report needs under `keep/`. On 2026-12-07 a real run broke
 that rule and lost the evidence of a whole check set: run 4 of the round
 `git-policy-cli-a-correcting-commit-stages-each-corrected-entry-once` wrote at least twelve check logs under `logs/`, its
 `keep/report.md` cited two of them by name, the clearing removed `logs/` when the run ended, and the round's merge owner found no log
 of any check on the round's final tree. So a path the report holds, read relative to the scratch folder, is moved into `keep/` at
 the same path first, and the clearing says each file it kept that way.

 Only the report is read, and only as text: a path counts when the report's text holds it exactly as a path relative to the scratch
 folder, which is a path whose first segment is an entry of the folder and whose segments name a place inside it. A bare file name
 (`report.md`) is no such path, and neither is a path of the worktree a report also cites (`package/a/b.ts`): neither names a place
 inside the scratch folder, so neither is moved or named in the line.

 The move is a rename inside the folder's own filesystem, so a kept file is never copied. It never writes over a file `keep/` already
 holds: that file stays, and the line says so. A path that is a folder, a symbolic link, or not there is left as the clearing leaves it
 today and said in one sentence, and a link is never followed, neither at the named path nor in a folder above it: a file outside the
 folder is not this clear's to move.

 @module
 */

import type { Stats, } from 'node:fs';
import {
  lstat,
  mkdir,
  readFile,
  rename,
} from 'node:fs/promises';
import {
  basename,
  dirname,
  join,
} from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { errorCodeOf, } from './error-code-of.ts';

//region Constants

/**
 The file a run's report is read from, inside the folder that stays when the run ends.
 */
export const REPORT_FILE_NAME = 'report.md';

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 What a path in a report is written with: the separator between its folders and its file name.
 */
const PATH_SEPARATOR = '/';

/**
 The runs of text a report is broken into before one is read as a path: a path's own characters, and nothing that ends a path in a
 sentence, so a comma, a bracket, a quote or a backtick around a path stays out of it.

 The regex is anchored to one character class and one quantifier over it, so it is linear in the report's length and backtracks
 nowhere; a report is a file one run wrote, and the walk is over its own text.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- one character class over the report's own text, linear, no backtracking.
const PATH_WORDS = /[A-Za-z0-9._/-]+/gu;

/**
 The segments that would name a place outside the folder the report sits in, which no path a clearing moves may hold.
 */
const SEGMENTS_THAT_LEAVE_THE_FOLDER: ReadonlySet<string> = new Set<string>([
  '',
  '.',
  '..',
],);

/**
 What a path may end with in a sentence and still name its file: a full stop, or the separator of a folder the sentence ends on.

 The regex is one character class with one quantifier and an end anchor, so it is linear in the run of path characters it is given
 and backtracks nowhere.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- one character class anchored at the end of a path word, linear.
const PUNCTUATION_AFTER_A_PATH = /[./]+$/u;

//endregion Constants

//region What one path the report names came to

/**
 What became of one path a run's report names, as the clearing says it.
 */
export type WhatBecameOfAPathTheReportNames =
  | {
    /**
     The file was moved into the kept folder at the same relative path.
     */
    readonly kind: 'kept';

    /**
     The path the report names, relative to the scratch folder.
     */
    readonly path: string;

    /**
     Where the file stands now, which is the same relative path below the kept folder.
     */
    readonly at: string;
  }
    | {
    /**
     A file already stands in the kept folder at that path, so that file stays and the one beside `keep/` goes with the rest.
     */
      readonly kind: 'already-kept';

    /**
     The path the report names, relative to the scratch folder.
     */
      readonly path: string;

    /**
     Where the file the kept folder already held stands.
     */
      readonly at: string;
    }
    | {
    /**
     Nothing was kept of the path, and this says what stands there instead.
     */
      readonly kind: 'left';

    /**
     The path the report names, relative to the scratch folder.
     */
      readonly path: string;

    /**
     Why nothing was kept of it, in words a reader acts on: a folder, a link, nothing there, or what the operating system answered.
     */
      readonly why: string;
    }
    | {
    /**
     The file is there and the move itself failed, so it is removed with the rest.
     */
      readonly kind: 'not-moved';

    /**
     The path the report names, relative to the scratch folder.
     */
      readonly path: string;

    /**
     Where the file was to be moved, inside the kept folder.
     */
      readonly at: string;

    /**
     What the operating system answered the move, in the words a reader acts on.
     */
      readonly answer: string;
    };

/**
 The files the clearing kept for a report, and what became of every path the report names.
 */
export type FilesTheReportNames = {
  /**
   How many files were moved into the kept folder, which is what the line's clause counts.
   */
  readonly kept: number;

  /**
   One sentence for every path the report names, in the order the report names them, and one for a report that could not be read.
   */
  readonly sentences: readonly string[];
};

//endregion What one path the report names came to

//region Reading the paths a report holds

/**
 Reads the paths one report's text holds, each as the path it names relative to the folder the report sits in.

 A path is a run of path characters holding at least one separator, so a bare file name is no path relative to the folder, and a path
 holding a segment that would leave the folder names no place inside it. Punctuation that follows a path in a sentence stays out, so a
 report's `` `logs/a.txt`. `` names `logs/a.txt`.

 @param reportText - the whole text of the run's report

 @returns every path the text holds, once each, in the order the report names them

 @example
 ```ts
 const paths = pathsTheReportNames({ reportText: 'The whole check set is in `logs/a.txt`.' },);
 ```
 */
export function pathsTheReportNames({ reportText, }: { readonly reportText: string },): readonly string[] {
  /**
   The paths the text holds, each once, in the order the report names them.
   */
  const named = new Set<string>();
  for (const match of reportText.matchAll(PATH_WORDS,)) {
    /**
     The run of path characters, without the punctuation a sentence ends a path with.
     */
    const written = withoutPunctuationAfterAPath({ written: match[0], },);
    /**
     The folders and the file name the run names, which a path needs more than one of.
     */
    const segments = written.split(PATH_SEPARATOR,);
    if (segments.length < 2) {
      continue;
    }
    if (segments.some(function leavesTheFolder(segment,) {
      return SEGMENTS_THAT_LEAVE_THE_FOLDER.has(segment,);
    },)) {
      continue;
    }
    named.add(
      segments.join(PATH_SEPARATOR,),
    );
  }
  return [...named,];
}

/**
 Reads one run of a report's path characters without the punctuation a sentence ends a path with: a full stop, or the separator a
 sentence ends a folder on.

 @param written - the run of path characters the report holds

 @returns the path it names

 @example
 ```ts
 const path = withoutPunctuationAfterAPath({ written: 'logs/a.txt.' },);
 ```
 */
function withoutPunctuationAfterAPath({ written, }: { readonly written: string },): string {
  return written.replace(
    PUNCTUATION_AFTER_A_PATH,
    '',
  );
}

/**
 Reads what one report is: its whole text, that it is not there, or why it could not be read.
 */
type TheReport =
  | {
    /**
     The report's whole text, which is the only file this step reads.
     */
    readonly kind: 'text';

    /**
     What the report holds.
     */
    readonly text: string;
  }
    | {
    /**
     The run left no report, so nothing is named and nothing is kept.
     */
      readonly kind: 'missing';
    }
    | {
    /**
     A report is there and may not be read, and this is what the operating system answered.
     */
      readonly kind: 'problem';

    /**
     What the operating system answered, in the words a reader acts on.
     */
      readonly problem: string;
    };

/**
 Reads one run's report once.

 @param keptFolder - the `keep/` folder that stays, which holds the report

 @returns the report's text, that it is not there, or why it could not be read

 @example
 ```ts
 const report = await theReportOf({ keptFolder: '/home/a/temp/agent/a-scratch/keep' },);
 ```
 */
async function theReportOf({ keptFolder, }: { readonly keptFolder: string },): Promise<TheReport> {
  try {
    return {
      kind: 'text',
      text: await readFile(
        join(
          keptFolder,
          REPORT_FILE_NAME,
        ),
        'utf8',
      ),
    };
  }
  catch (error) {
    return (errorCodeOf(error,) === MISSING_PATH_CODE)
      ? { kind: 'missing', }
      : {
        kind: 'problem',
        problem: caughtValueText(error,),
      };
  }
}

//endregion Reading the paths a report holds

//region Keeping the files it names

/**
 Moves every file a run's report names into the kept folder at the same relative path, before the clearing removes what is beside it.

 A path whose first segment is no entry of the folder names a place outside the run's scratch folder, which is the worktree path a
 report also cites, so it is neither moved nor mentioned. A path below `keep/` is where the file already stands, so nothing is read of
 it. A report that is not there names nothing, and one that may not be read is said, because the files it would have named go with the
 rest.

 @param folder - the run's scratch folder, which the clearing is about to take everything beside `keep/` of

 @param entries - every entry the folder holds, as the clearing listed them

 @param keptFolder - the `keep/` folder that stays, which the named files are moved into

 @returns the files moved, and one sentence for every path the report names

 @example
 ```ts
 const keeping = await keepTheFilesTheReportNames({ folder: '/home/a/temp/agent/a-scratch', entries: ['keep', 'logs'], keptFolder: '/home/a/temp/agent/a-scratch/keep' },);
 ```
 */
export async function keepTheFilesTheReportNames({
  folder,
  entries,
  keptFolder,
}: {
  readonly folder: string;
  readonly entries: readonly string[];
  readonly keptFolder: string;
},): Promise<FilesTheReportNames> {
  /**
   What the report is, which is read once and before anything beside the kept folder is removed.
   */
  const report = await theReportOf({ keptFolder, },);
  if (report.kind === 'problem') {
    return {
      kept: 0,
      sentences: [`its report could not be read, so no file it names was kept (${report.problem})`,],
    };
  }
  if (report.kind === 'missing') {
    return {
      kept: 0,
      sentences: [],
    };
  }
  /**
   Every path the report holds, which names a place inside the folder only at an entry the folder holds.
   */
  const held = pathsTheReportNames({ reportText: report.text, },);
  /**
   The paths that name a place beside the kept folder, in the order the report holds them.
   */
  const named = held
    .filter(function namesAnEntryOfTheFolder(path,) {
      /**
       The entry the path starts at, which is no place inside the folder unless the folder holds it.
       */
      const [first,] = path.split(PATH_SEPARATOR,);
      return (first !== undefined)
        && (first !== basename(keptFolder,))
        && entries.includes(first,);
    },);
  /**
   What became of each path, which are moves of disjoint paths that wait on nothing of one another.
   */
  const fates = await Promise.all(named.map(function fateOf(path,) {
    return whatBecameOfThePath({
      folder,
      keptFolder,
      path,
    },);
  },),);
  /**
   Every path that was moved into the kept folder.
   */
  const moved = fates.filter(function wasMoved(fate,) {
    return fate.kind === 'kept';
  },);
  return {
    kept: moved.length,
    sentences: fates.map(function sentenceOf(fate,) {
      return sentenceOfAPathTheReportNames({ fate, },);
    },),
  };
}

/**
 Keeps one path a report names, saying what became of it.

 The path is read from the folder down, without following anything, so a symbolic link above the file is no way out of the folder. A
 file already in the kept folder at that path keeps its place: a rename of one file of a folder over another is a move that loses the
 file that was there.

 @param folder - the run's scratch folder, which the path is read inside

 @param keptFolder - the `keep/` folder that stays, which the file is moved into

 @param path - the path the report names, relative to the scratch folder

 @returns the file that was moved, or why nothing was kept of it

 @example
 ```ts
 const fate = await whatBecameOfThePath({ folder: '/home/a/temp/agent/a-scratch', keptFolder: '/home/a/temp/agent/a-scratch/keep', path: 'logs/a.txt' },);
 ```
 */
async function whatBecameOfThePath({
  folder,
  keptFolder,
  path,
}: {
  readonly folder: string;
  readonly keptFolder: string;
  readonly path: string;
},): Promise<WhatBecameOfAPathTheReportNames> {
  /**
   The folders and the file name the report gives, which the walk reads one at a time.
   */
  const segments = path.split(PATH_SEPARATOR,);
  /**
   Where the kept folder holds the file at the same relative path.
   */
  const at = join(
    keptFolder,
    ...segments,
  );
  /**
   What stands at the path, read from the folder's own entry down.
   */
  const shown = await whatStandsAtThePath({
    folder,
    segments,
  },);
  if (shown.kind !== 'file') {
    return {
      kind: 'left',
      path,
      why: (shown.kind === 'left') ? shown.why : 'it is a folder',
    };
  }
  /**
   What the kept folder holds at that path, which a move must never write over.
   */
  const held = await lstatOrTheAnswer({ path: at, },);
  if ('shown' in held) {
    return {
      kind: 'already-kept',
      path,
      at,
    };
  }
  if (held.code !== MISSING_PATH_CODE) {
    return {
      kind: 'not-moved',
      path,
      at,
      answer: held.answer,
    };
  }
  try {
    await mkdir(
      dirname(at,),
      { recursive: true, },
    );
    await rename(
      join(
        folder,
        ...segments,
      ),
      at,
    );
    return {
      kind: 'kept',
      path,
      at,
    };
  }
  catch (error) {
    return {
      kind: 'not-moved',
      path,
      at,
      answer: caughtValueText(error,),
    };
  }
}

/**
 Reads what stands at a path a report names, from the scratch folder's own entry down.

 A folder above the file is the only thing the walk reads through: a link is never followed, and neither is a file, so a path that
 would leave the folder is a path nothing is kept of.

 @param folder - the run's scratch folder, which the walk starts at

 @param segments - the folders and the file name the report gives

 @returns the file, or why nothing was kept of it

 @example
 ```ts
 const shown = await whatStandsAtThePath({ folder: '/home/a/temp/agent/a-scratch', segments: ['logs', 'a.txt'] },);
 ```
 */
async function whatStandsAtThePath({
  folder,
  segments,
}: {
  readonly folder: string;
  readonly segments: readonly string[];
},): Promise<WhatStandsAtAPath> {
  /**
   The folder or file name this step reads, and the segments below it that are still to be read.
   */
  const [first, ...below] = segments;
  // Every folder above the file is read before the file itself, so a link anywhere above it stops the walk where it stands.
  if ((first === undefined) || (below.length === 0)) {
    return whatStandsAt({ path: join(
      folder,
      ...segments,
    ), },);
  }
  /**
   The folder this step reads, which holds the segment below it.
   */
  const above = join(
    folder,
    first,
  );
  /**
   What stands at that folder.
   */
  const shown = await whatStandsAt({ path: above, },);
  if (shown.kind === 'file') {
    return {
      kind: 'left',
      why: `a file stands above it (${above})`,
    };
  }
  if (shown.kind === 'left') {
    return {
      kind: 'left',
      why: `it cannot be read through ${above} (${shown.why})`,
    };
  }
  return whatStandsAtThePath({
    folder: above,
    segments: below,
  },);
}

/**
 What stands at one path of a run's scratch folder, read without following anything: a file, a folder the walk reads through, or the
 reason nothing is kept of what is there.
 */
type WhatStandsAtAPath =
  | {
    /**
     A regular file stands there, which the move keeps.
     */
    readonly kind: 'file';
  }
    | {
    /**
     A folder stands there, which the walk reads through.
     */
      readonly kind: 'folder';
    }
    | {
    /**
     Nothing was kept of the path, and this says what stands there instead.
     */
      readonly kind: 'left';

    /**
     Why nothing was kept of it, in words a reader acts on.
     */
      readonly why: string;
    };

/**
 Reads what stands at one path, without following it: a link is a link, and a path that is not there is not there.

 @param path - the path to read

 @returns a regular file, a folder, or why nothing is kept of what stands there

 @example
 ```ts
 const shown = await whatStandsAt({ path: '/home/a/temp/agent/a-scratch/logs/a.txt' },);
 ```
 */
async function whatStandsAt({ path, }: { readonly path: string },): Promise<WhatStandsAtAPath> {
  /**
   What the operating system read of the path itself.
   */
  const held = await lstatOrTheAnswer({ path, },);
  if (!('shown' in held)) {
    return {
      kind: 'left',
      why: (held.code === MISSING_PATH_CODE)
        ? 'nothing is there'
        : `it could not be read (${held.answer})`,
    };
  }
  /**
   What the operating system read of the path itself.
   */
  const { shown, } = held;
  if (shown.isFile()) {
    return { kind: 'file', };
  }
  if (shown.isDirectory()) {
    return { kind: 'folder', };
  }
  if (shown.isSymbolicLink()) {
    return {
      kind: 'left',
      why: 'it is a symbolic link',
    };
  }
  return {
    kind: 'left',
    why: 'it is no regular file',
  };
}

/**
 What `lstat` answered: what it read of the path, or the code and the words of the operating system's refusal.
 */
type WhatLstatAnswered =
  | {
    /**
     What the operating system read of the path itself.
     */
    readonly shown: Stats;
  }
    | {
    /**
     The code the failure carries.
     */
      readonly code: string;

    /**
     The failure in the words a reader acts on.
     */
      readonly answer: string;
    };

/**
 Reads one path's own entry, without following anything, keeping the operating system's refusal rather than throwing it.

 @param path - the path to read

 @returns what stands there, or the code and the words of the refusal

 @example
 ```ts
 const held = await lstatOrTheAnswer({ path: '/home/a/temp/agent/a-scratch/logs' },);
 ```
 */
async function lstatOrTheAnswer({ path, }: { readonly path: string },): Promise<WhatLstatAnswered> {
  try {
    return { shown: await lstat(path,), };
  }
  catch (error) {
    return {
      code: errorCodeOf(error,),
      answer: caughtValueText(error,),
    };
  }
}

//endregion Keeping the files it names

//region What a person reads

/**
 Reads what became of one path a report names into the sentence the clearing's line carries.

 @param fate - what became of the path

 @returns the sentence, which names the path, what was done with it, and where it stands now

 @example
 ```ts
 const sentence = sentenceOfAPathTheReportNames({ fate },);
 ```
 */
function sentenceOfAPathTheReportNames({ fate, }: { readonly fate: WhatBecameOfAPathTheReportNames },): string {
  if (fate.kind === 'kept') {
    return `the report names ${fate.path}, and it was moved to ${fate.at}`;
  }
  if (fate.kind === 'already-kept') {
    return `the report names ${fate.path}, and a file already stands at ${fate.at}, so that one stays and the one beside the kept folder goes with the rest`;
  }
  if (fate.kind === 'left') {
    return `the report names ${fate.path}, and ${fate.why}, so nothing was kept for it`;
  }
  return `the report names ${fate.path}, and it could not be moved to ${fate.at} (${fate.answer}), so it goes with the rest`;
}

//endregion What a person reads
