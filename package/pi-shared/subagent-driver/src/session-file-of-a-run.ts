/**
 The session file of an earlier run, which a run that resumes it needs: named by the summary that run wrote when it ended, or by the
 record it wrote as soon as it knew the path.

 A run killed by the out-of-memory daemon, by `systemctl --user stop`, by its unit's `RuntimeMaxSec` or by a reboot writes no summary,
 so the summary alone once answered "no session" for a conversation of more than two hours (`doc/troubleshooting/` holds the
 reading). The record the run leaves before its prompt is what a start reads when no summary stands.

 @module
 */

import {
  readFile,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { errorCodeOf, } from './error-code-of.ts';
import {
  fieldsOf,
  isRecord,
} from './read-pi-fields.ts';
import {
  SESSION_FILE_RECORD_NAME,
  sessionFileInTheRecordOf,
} from './the-record-of-a-runs-session-file.ts';

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 The summary a finished run writes, which names its session file.
 */
const SUMMARY_FILE_NAME = 'summary.json';

/**
 A run whose summary names no session file, so the run asked for cannot resume it.
 */
export class SessionFileUnreadableError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'SessionFileUnreadableError';
}

/**
 Says what a start answers about a run it cannot continue, in the one sentence a reader acts on: the run, the path it looked for, and
 what the reader can do instead.

 @param runFolder - the run, as its folder names it

 @param reason - what this start found instead of a session file

 @returns the one sentence

 @example
 ```ts
 const said = cannotBeContinuedOf({ runFolder: 'a-1', reason: 'there is no session file', },);
 ```
 */
function cannotBeContinuedOf({
  runFolder,
  reason,
  next,
}: {
  readonly runFolder: string;
  readonly reason: string;

  /**
   What a reader can do instead, for the states a person meets, which is absent for the ones only a damaged file makes.
   */
  readonly next?: string;
},): string {
  // One sentence, whatever it carries: a reader of a start's one line reads one line, and the semicolon is where the reason ends and
  // what to do instead begins.
  return `The run ${runFolder} cannot be continued: ${reason}${(next === undefined) ? '' : `; ${next}`}.`;
}

/**
 Says what a person does about a run that left no session file at all, which is every run started before this package wrote a record
 of the path: the round is started again without `--session-of`, and a run started after this change leaves the record.

 @returns the words after the reason, which begin with what a person does and end before the sentence's full stop

 @example
 ```ts
 const next = whatAPersonCanDoInstead();
 ```
 */
function whatAPersonCanDoInstead(): string {
  return 'start the round again without --session-of, in a new conversation, and a run started after this change leaves that record before its first prompt';
}

/**
 Reads the session file out of a summary's text.

 @param shown - the summary as the driver wrote it

 @param runFolder - the run folder, for the message

 @returns the session file

 @throws SessionFileUnreadableError when the summary is not a record, or names no session file

 @example
 ```ts
 const file = sessionFileInSummary({ shown: '{"sessionStats":{"sessionFile":"/s/a.jsonl"}}', runFolder: 'a-1', },);
 ```
 */
export function sessionFileInSummary({
  shown,
  runFolder,
}: {
  readonly shown: string;
  readonly runFolder: string;
}): string {
  /**
   What the summary holds, of any shape.
   */
  const summary: unknown = JSON.parse(shown,);
  if (!isRecord(summary,)) {
    throw new SessionFileUnreadableError(
      `The summary of run ${runFolder} is not a JSON object, so the run this one would resume names no session file.`,
    );
  }
  /**
   Pi's own session statistics.
   */
  const { sessionFile, } = fieldsOf(summary.sessionStats,);
  if (((typeof sessionFile) !== 'string') || (sessionFile === '')) {
    throw new SessionFileUnreadableError(
      `The summary of run ${runFolder} names no session file (sessionStats.sessionFile), so there is nothing to resume. Read ${join(
        runFolder,
        SUMMARY_FILE_NAME,
      )} to see how that run ended.`,
    );
  }
  return sessionFile;
}

/**
 Says what a start found in the summary of the run it was asked to continue, or that the summary is not there at all.

 A summary that is there and cannot be read stops the start, as a store that cannot be read does: "not there" and "could not be
 read" are told apart by the operating system's own answer alone.

 @param summaryFile - the summary's path

 @param runFolder - the run folder, for the message

 @returns the session file the summary names, or that no summary names one

 @throws SessionFileUnreadableError when the summary is there and cannot be read

 @example
 ```ts
 const named = await sessionFileOfAFinishedRun({ summaryFile: '/runs/a-1/summary.json', runFolder: 'a-1', },);
 ```
 */
async function sessionFileOfAFinishedRun({
  summaryFile,
  runFolder,
}: {
  readonly summaryFile: string;
  readonly runFolder: string;
},): Promise<{ readonly file?: string }> {
  /**
   The summary's text, or why there is none to read.
   */
  const read = await textOfTheSummaryIn({ summaryFile, },);
  if ('absent' in read) {
    return {};
  }
  if ('unreadable' in read) {
    throw new SessionFileUnreadableError(cannotBeContinuedOf({
      runFolder,
      reason: read.unreadable,
    },),);
  }
  try {
    return { file: sessionFileInSummary({
      shown: read.text,
      runFolder,
    },), };
  }
  catch (error) {
    // A summary that names no session file is no stop: a run whose statistics ask Pi never answered ends with one, and the record
    // it wrote before its prompt still names the conversation a reader wants continued.
    if (error instanceof SessionFileUnreadableError) {
      return {};
    }
    // Anything else a summary's text raises is a summary this start cannot read, which is one sentence naming the file and never the
    // stack of the parser that met it: the driver writes a summary whole by a link, so this is a file something else wrote.
    throw new SessionFileUnreadableError(cannotBeContinuedOf({
      runFolder,
      reason: `${summaryFile} is not a summary this start can read: ${firstLineOf({ error, },)}`,
    },),);
  }
}

/**
 Reads the one line of an error this package prints, which is the first line of what it says.

 @param error - the value a read or a parse threw

 @returns its first line, with nothing of a stack

 @example
 ```ts
 const said = firstLineOf({ error: new SyntaxError('Unterminated string in JSON'), },);
 ```
 */
function firstLineOf({ error, }: { readonly error: unknown },): string {
  /**
   What the error says, as one string.
   */
  const said = String(error,);
  /**
   Its first line, which is the one this package prints.
   */
  const [first] = said.split(
    '\n',
  );
  return first ?? '';
}

/**
 What a run's summary says, or why there is none this start can read.
 */
type SummaryText =
  | { readonly text: string }
    | { readonly absent: true }
    | { readonly unreadable: string };

/**
 Reads the text of a run's summary, or says why there is none this start can read.

 A summary that is there and cannot be read stops the start, as a store that cannot be read does: "not there" and "could not be
 read" are told apart by the operating system's own answer alone.

 @param summaryFile - the summary's path

 @returns the text, that no summary is there, or why it could not be read

 @example
 ```ts
 const read = await textOfTheSummaryIn({ summaryFile: '/runs/a-1/summary.json', },);
 ```
 */
async function textOfTheSummaryIn({ summaryFile, }: { readonly summaryFile: string },): Promise<SummaryText> {
  try {
    return { text: await readFile(
      summaryFile,
      'utf8',
    ), };
  }
  catch (error) {
    return errorCodeOf(error,) === MISSING_PATH_CODE
      ? { absent: true, }
      : { unreadable: `${summaryFile} could not be read: ${String(error,)}` };
  }
}

/**
 Says what this start found at the session file an earlier run named: whether it is one this start can hand Pi.

 An absent session file is no resume at all: Pi opens a path that is not there as a new, empty session
 (`@earendil-works/pi-coding-agent` 1.8.0, `dist/core/session-manager.js:1367`), so a start that handed one on would silently begin
 a new conversation where the reader expected the old one.

 @param sessionFile - the path an earlier run named

 @returns the path, or what this start found there instead

 @throws SessionFileUnreadableError when the path holds no ordinary file this start can read

 @example
 ```ts
 const checked = await sessionFileToHandOn({ sessionFile: '/s/a.jsonl', namedBy: 'its summary', runFolder: 'a-1', },);
 ```
 */
async function sessionFileToHandOn({
  sessionFile,
  namedBy,
  runFolder,
}: {
  readonly sessionFile: string;
  readonly namedBy: string;
  readonly runFolder: string;
},): Promise<string> {
  try {
    /**
     What the path holds.
     */
    const status = await stat(sessionFile,);
    if (!status.isFile()) {
      throw new SessionFileUnreadableError(cannotBeContinuedOf({
        runFolder,
        reason: `${namedBy} names the session file ${sessionFile}, which is not an ordinary file this start can read`,
      },),);
    }
  }
  catch (error) {
    if (error instanceof SessionFileUnreadableError) {
      throw error;
    }
    throw new SessionFileUnreadableError(cannotBeContinuedOf({
      runFolder,
      reason: errorCodeOf(error,) === MISSING_PATH_CODE
        ? `${namedBy} names the session file ${sessionFile}, which is not there`
        : `${namedBy} names the session file ${sessionFile}, which could not be read: ${String(error,)}`,
    },),);
  }
  return sessionFile;
}

/**
 Reads the session file of an earlier run in the runs folder: the one its summary names, or, when no summary stands, the one its own
 record names.

 @param runsFolder - folder the driver writes one run folder per run into

 @param runFolder - the earlier run's folder's name

 @returns the session file

 @throws SessionFileUnreadableError when neither the summary nor the record names a session file this start can read, naming the run
 and the paths it looked for

 @example
 ```ts
 const file = await sessionFileOfRun({ runsFolder: '/runs', runFolder: 'copy-route-4', },);
 ```
 */
export async function sessionFileOfRun({
  runsFolder,
  runFolder,
}: {
  readonly runsFolder: string;
  readonly runFolder: string;
}): Promise<string> {
  /**
   That run's own folder.
   */
  const folder = join(
    runsFolder,
    runFolder,
  );
  /**
   Where that run's summary is, which is what a run that ended leaves.
   */
  const summaryFile = join(
    folder,
    SUMMARY_FILE_NAME,
  );
  /**
   Where that run records the session file, which is what a run leaves before its prompt and before any kill.
   */
  const recordFile = join(
    folder,
    SESSION_FILE_RECORD_NAME,
  );
  /**
   The session file the summary names, when there is a summary to read.
   */
  const ofTheSummary = await sessionFileOfAFinishedRun({
    summaryFile,
    runFolder,
  },);
  if (ofTheSummary.file !== undefined) {
    return await sessionFileToHandOn({
      sessionFile: ofTheSummary.file,
      namedBy: 'its summary',
      runFolder,
    },);
  }
  /**
   What the run left of its session file before it ended, when it never ended.
   */
  const recorded = await sessionFileInTheRecordOf({ runFolder: folder, },);
  if ('file' in recorded) {
    return await sessionFileToHandOn({
      sessionFile: recorded.file,
      namedBy: 'the record it left',
      runFolder,
    },);
  }
  throw new SessionFileUnreadableError(cannotBeContinuedOf({
    runFolder,
    ...(('problem' in recorded)
      ? { reason: recorded.problem, }
      : {
        reason: `neither ${summaryFile} nor ${recordFile} names a session file this start can continue`,
        next: whatAPersonCanDoInstead(),
      }),
  },),);
}
