/**
 Adds one line to the summary a run already wrote, without replacing what the driver recorded: the line the step after a run's unit
 ended owes a reader, which the driver could not write because the step runs once the unit has ended.

 The summary is rewritten whole under a temporary name and renamed into place, so a reader opening the summary sees either the
 driver's record or the record with the added field.

 @module
 */

import { randomBytes, } from 'node:crypto';
import {
  rename,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { errorCodeOf, } from './error-code-of.ts';
import { isRecord, } from './read-pi-fields.ts';
import { readOrdinaryFile, } from './read-ordinary-file.ts';

/**
 The field a run's summary holds the line the Markdown line-break step reports in, which is absent for a run that took no step at
 all, as a run without a worktree does.
 */
export const MARKDOWN_LINE_BREAKS_FIELD = 'markdownLineBreaks';

/**
 The summary's own name in a run folder.
 */
const SUMMARY_FILE_NAME = 'summary.json';

/**
 The name the summary is written under before it takes its own name, as the driver's own summary write leaves it.
 */
const UNFINISHED_NAME = '.summary.json.markdown-line-breaks';

/**
 How many random bytes name that file, which keeps two writes of one folder apart.
 */
const UNFINISHED_NAME_BYTES = 8;

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 What adding the line answered: nothing when it was written, or why it was not.
 */
export type SummaryLineWritten = {
  /**
   Why no line was added to the summary, which is absent when the line was added or when there was no summary to add it to.
   */
  readonly problem?: string;
};

/**
 What reading a run's summary gave: its text, the absence of a summary, or why it could not be read.
 */
type SummaryRead =
  | { readonly text: string }
    | { readonly absent: true }
    | { readonly problem: string };

/**
 What parsing a summary's text gave: its fields as data, or why its text is no summary.
 */
type ParsedSummary =
  | { readonly summary: Readonly<Record<string, unknown>> }
    | { readonly problem: string };

/**
 Reads a run's summary, telling an absent summary from one that could not be read.

 @param summaryFile - the summary's path

 @returns the text, the absence of a summary, or why it could not be read

 @example
 ```ts
 const read = await summaryTextIn({ summaryFile: '/runs/a-1/summary.json', });
 ```
 */
async function summaryTextIn({ summaryFile, }: { readonly summaryFile: string },): Promise<SummaryRead> {
  try {
    return { text: await readOrdinaryFile(summaryFile,), };
  }
  catch (error) {
    // A run folder with no summary is a run that wrote none, which this step leaves as it is.
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return { absent: true, };
    }
    return { problem: `the summary could not be read: ${caughtValueText(error,)}`, };
  }
}

/**
 Parses a run's summary as data, refusing anything that is no JSON object.

 @param shown - the summary's text

 @returns its fields, or why the text is no summary

 @example
 ```ts
 const parsed = parsedSummaryOf({ shown: '{"endReason":"idle"}', });
 ```
 */
function parsedSummaryOf({ shown, }: { readonly shown: string },): ParsedSummary {
  try {
    /**
     The summary as parsed.
     */
    const parsed: unknown = JSON.parse(shown,);
    if (!isRecord(parsed,)) {
      return { problem: 'the summary is no JSON object', };
    }
    return { summary: parsed, };
  }
  catch (error) {
    return { problem: `the summary is not JSON: ${caughtValueText(error,)}`, };
  }
}

/**
 Adds one line to one run's summary, leaving every field the driver wrote as it was.

 A run folder with no summary holds the record of a run that was killed before it wrote one; adding one there would make a start
 that no run happened look like a finished run, so nothing is written and nothing is a problem.

 @param runFolder - the folder the run wrote its summary in

 @param line - the line to add, which this writes whole as the field's value

 @param field - the summary field the line goes under, the Markdown line's own unless a caller names another

 @returns nothing when the line was added or no summary was there, or what stopped it

 @example
 ```ts
 await addLineToARunsSummary({ runFolder: '/runs/a-1', line: 'inserted the missing line breaks of 1 Markdown file in one commit', });
 ```
 */
export async function addLineToARunsSummary({
  runFolder,
  line,
  field = MARKDOWN_LINE_BREAKS_FIELD,
}: {
  readonly runFolder: string;
  readonly line: string;
  readonly field?: string;
},): Promise<SummaryLineWritten> {
  /**
   The summary's path.
   */
  const summaryFile = join(
    runFolder,
    SUMMARY_FILE_NAME,
  );
  /**
   What reading the summary gave.
   */
  const read = await summaryTextIn({ summaryFile, },);
  if ('absent' in read) {
    return {};
  }
  if ('problem' in read) {
    return { problem: read.problem, };
  }
  /**
   What parsing the summary gave.
   */
  const parsed = parsedSummaryOf({ shown: read.text, },);
  if ('problem' in parsed) {
    return { problem: parsed.problem, };
  }
  /**
   The summary with the line added, which keeps every field the driver wrote.
   */
  const updated = {
    ...parsed.summary,
    [field]: line,
  };
  /**
   The temporary name the summary is written under before it takes its own name.
   */
  const unfinishedFile = join(
    runFolder,
    `${UNFINISHED_NAME}-${randomBytes(
      UNFINISHED_NAME_BYTES,
    )
      .toString('hex',)}`,
  );
  try {
    await writeFile(
      unfinishedFile,
      `${JSON.stringify(
        updated,
        null,
        2,
      )}\n`,
      { flag: 'wx', },
    );
    await rename(
      unfinishedFile,
      summaryFile,
    );
    return {};
  }
  catch (error) {
    await rm(
      unfinishedFile,
      { force: true, },
    );
    return { problem: `the summary could not be written: ${caughtValueText(error,)}`, };
  }
}
