/**
 Reads the paths one run's `keep/report.md` names, relative to the scratch folder the report sits in.

 `the-paths-a-runs-report-names.ts` re-exports the report file name and the path reader at the path callers knew.

 @module
 */

import {
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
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
export const MISSING_PATH_CODE = 'ENOENT';

/**
 What a path in a report is written with: the separator between its folders and its file name.
 */
export const PATH_SEPARATOR = '/';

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
export async function theReportOf({ keptFolder, }: { readonly keptFolder: string },): Promise<TheReport> {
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
