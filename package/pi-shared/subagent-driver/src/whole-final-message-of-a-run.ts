/**
 One finished run's whole report, read out of the Pi session file the summary names.

 The summary's own `lastAssistantText` keeps the last assistant message the driver heard, whole, and `longestAssistantText` keeps
 the longest message the run said since its last prompt when a later short message replaced it. The report this prints is the
 longest assistant message the session holds since the last prompt the driver delivered, so a run that answered a later notice
 with a one-paragraph confirmation still prints the report it wrote before that notice, and so a resumed session does not print an
 earlier run's longer report. The reading itself is the one a review's last message is saved from, so a session file is parsed in
 one place and not two.

 @module
 */

import { join, } from 'node:path';
import { errorCodeOf, } from './error-code-of.ts';
import { longestAssistantTextIn, } from './last-message-of-a-review.ts';
import { readOrdinaryFile, } from './read-ordinary-file.ts';
import {
  type SummaryOfARun,
  summaryIn,
} from './report-of-a-run.ts';
import {
  SessionFileUnreadableError,
  sessionFileInSummary,
} from './session-file-of-a-run.ts';

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 A run's whole final message, or the line to print for a run whose message cannot be read.
 */
export type WholeFinalMessage =
  | {
    readonly kind: 'a-message';

    /**
     The run folder, as the caller named it.
     */
    readonly runFolder: string;

    /**
     What the summary says of the run, for the heading above the message.
     */
    readonly summary: SummaryOfARun;

    /**
     The run's report, whole: the longest assistant message since the last prompt the driver delivered.
     */
    readonly text: string;
  }
    | {
      readonly kind: 'no-message';

      /**
       The line that says why this run gives no message.
       */
      readonly line: string;
    };

/**
 Reads a file that a run may have written, and answers empty text when it is not there.

 Empty text is no file a run writes: a summary is a JSON object and a session is a record per line, so a run that wrote one wrote
 more than nothing.

 @param file - path the driver wrote to

 @returns the file's text, or empty text when no file is there

 @throws the error the read gave, other than a path that is not there

 @example
 ```ts
 const shown = await readIfThere('/runs/a-round-1/summary.json');
 ```
 */
async function readIfThere(file: string,): Promise<string> {
  try {
    return await readOrdinaryFile(file,);
  }
  catch (error) {
    if (errorCodeOf(error,) !== MISSING_PATH_CODE) {
      throw error;
    }
    return '';
  }
}

/**
 Reads the session file a run's summary names.

 @param shown - summary's text, as the driver wrote it

 @param runFolder - run folder, for the line a refusal carries

 @returns the session file, or the line the refusal already writes

 @example
 ```ts
 const session = sessionFileOrLine({ shown, runFolder: '/runs/a-round-1' },);
 ```
 */
function sessionFileOrLine({
  shown,
  runFolder,
}: {
  readonly shown: string;
  readonly runFolder: string;
},): {
  readonly kind: 'a-file';
  readonly file: string
} | {
  readonly kind: 'no-file';
  readonly line: string
} {
  try {
    return {
      kind: 'a-file',
      file: sessionFileInSummary({
        shown,
        runFolder,
      },),
    };
  }
  catch (error) {
    // A summary another tool wrote may hold no JSON at all, and the file's own name is what a reader needs to repair it.
    if (error instanceof SyntaxError) {
      /**
       The file the summary belongs to, which is what a reader repairs.
       */
      const file = join(
        runFolder,
        'summary.json',
      );
      return {
        kind: 'no-file',
        line: `${file}: its summary is not valid JSON, so the session it names cannot be read from it: ${error.message}`,
      };
    }
    if (!(error instanceof SessionFileUnreadableError)) {
      throw error;
    }
    return {
      kind: 'no-file',
      line: error.message,
    };
  }
}

/**
 Reads one finished run's whole final message.

 @param runFolder - run folder, as the driver made it; its summary names the session file

 @returns the message and the summary above it, or the line that says why there is none

 @example
 ```ts
 const read = await wholeFinalMessageOf({ runFolder: '/runs/a-round-1', },);
 ```
 */
export async function wholeFinalMessageOf({ runFolder, }: {
  readonly runFolder: string;
},): Promise<WholeFinalMessage> {
  /**
   Where that run's summary is, which is the record naming its session.
   */
  const summaryFile = join(
    runFolder,
    'summary.json',
  );
  /**
   The summary's text, or nothing at all when that run wrote none.
   */
  const shown = await readIfThere(summaryFile,);
  if (shown === '') {
    return {
      kind: 'no-message',
      line: `${runFolder}: no summary.json, so no session is named and no final message is read`,
    };
  }
  /**
   The session file the summary names, or the line its own refusal already writes.
   */
  const session = sessionFileOrLine({
    shown,
    runFolder,
  },);
  if (session.kind === 'no-file') {
    return {
      kind: 'no-message',
      line: session.line,
    };
  }
  /**
   The session's text, which Pi wrote and may still be writing.
   */
  const written = await readIfThere(session.file,);
  if (written === '') {
    return {
      kind: 'no-message',
      line: `${runFolder}: its summary names the session file ${session.file}, which is not there`,
    };
  }
  /**
   The run's report, whole: the longest assistant message the session holds since the last prompt the driver delivered.
   */
  const text = longestAssistantTextIn({ shown: written, },);
  if (text === '') {
    return {
      kind: 'no-message',
      line: `${runFolder}: the session file ${session.file} holds no assistant message, so the run ended with none to read`,
    };
  }
  return {
    kind: 'a-message',
    runFolder,
    summary: summaryIn({ shown, },),
    text,
  };
}

/**
 Reads the lines one read answer prints, the heading the package's other report command prints first.

 @param read - what the reading answered

 @returns the block to print: the run's own heading and every line of its message

 @example
 ```ts
 const lines = wholeMessageLinesOf({ read: await wholeFinalMessageOf({ runFolder: '/runs/a-1' },) },);
 ```
 */
export function wholeMessageLinesOf({ read, }: {
  readonly read: WholeFinalMessage;
},): readonly string[] {
  if (read.kind === 'no-message') {
    return [read.line,];
  }
  return [
    `=== ${read.runFolder}: ${read.summary
      .endReason
      ?? 'no-end-reason'}, `
      + `${String(read.summary
        .turns
        ?? 0,)} turns, ${String(read.text
          .length,)} characters`,
    ...read.text
      .split('\n',),
  ];
}
