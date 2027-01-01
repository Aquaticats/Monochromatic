/**
 The parts of a send-back of an ended agent into its own conversation: its branch, the session file its newest attempt wrote, the
 whole brief a new attempt reads, and the keys the coordinating session's handled and not-yet-merged files give up once the agent
 goes back, including a handled entry that names a run folder.

 A send-back starts a new attempt under the same run name and branch, with the session file of the newest attempt and the turn
 cap sized from the runs. Nothing here signals a run or edits a branch.

 @module
 */

import {
  rename,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { pid, } from 'node:process';
import {
  HANDLED_RUN_SEPARATOR,
  keyInStateLine,
} from './agent-watch-state-files.ts';
import {
  SEND_BACK_HEAD,
  SEND_BACK_TAIL,
} from './briefs/send-back-template.ts';
import { errorCodeOf, } from './error-code-of.ts';
import { isDigitsOnly, } from './text-of-an-option.ts';
import {
  NotAnOrdinaryFileError,
  readOrdinaryFile,
} from './read-ordinary-file.ts';
import {
  fieldsOf,
  isRecord,
} from './read-pi-fields.ts';
import {
  attemptsOfARun,
  entriesOrNothingIn,
  SUMMARY_FILE_NAME,
} from './newest-finished-run-of-a-name.ts';
import { wordsInProse, } from './words-of-a-text.ts';
import { REFUSED_START_RECORD_NAME, } from './what-a-refused-start-kept.ts';

//region Constants

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 The number of characters of a run's name that a key is: the start of its name a coordinator's keys file holds.
 */
export const RUN_NAME_KEY_CHARACTERS = 40;

/**
 The text every send-back brief must carry, which is what proves the quoted rule reached it.
 */
const SYNTHETIC_LOAD_MARKER = 'stress-ng';

/**
 The end of a brief file's `.md` extension, which the whole brief's extension replaces.
 */
const MARKDOWN_EXTENSION = '.md';

/**
 The extension every whole brief written beside the brief it was made from has.
 */
export const WHOLE_BRIEF_EXTENSION = '.whole.md';

/**
 How much of the launch command's standard error the sent-back line prints, in characters.
 */
export const LAUNCH_STDERR_CHARACTERS = 120;

/**
 A state file that is not there yet, as a symbol so no file's text can be mistaken for one.
 */
const NO_WORD_FILE: unique symbol = Symbol('state file that is not there yet');

/**
 A send-back of an ended agent that cannot be made.
 */
export class SendBackOfAnEndedAgentError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'SendBackOfAnEndedAgentError';
}

//endregion Constants

//region The run's key, session and branch

/**
 Reads the key a run's name stands under in the coordinator's keys file: its first forty characters.

 @param name - the run's full name

 @returns the key

 @example
 ```ts
 const key = keyOfRunName({ name: 'copy-route-a-very-long-name' },);
 ```
 */
export function keyOfRunName({ name, }: { readonly name: string },): string {
  return name.slice(
    0,
    RUN_NAME_KEY_CHARACTERS,
  );
}

/**
 Reads the number of a run folder of one name, or nothing when the entry is not one.

 @param entry - one entry of the runs folder

 @param name - the run's full name

 @returns the attempt's number, or nothing

 @example
 ```ts
 const number = runNumberInFolder({ entry: 'copy-route-4', name: 'copy-route' },);
 ```
 */
export function runNumberInFolder({
  entry,
  name,
}: {
  readonly entry: string;
  readonly name: string;
},): { readonly number?: number } {
  /**
   The prefix a folder of this run carries.
   */
  const prefix = `${name}-`;
  if (!entry.startsWith(prefix,)) {
    return {};
  }
  /**
   The number's text.
   */
  const written = entry.slice(prefix.length,);
  return isDigitsOnly(written,) ? { number: Number(written,), } : {};
}

/**
 What a send-back resumes: the newest attempt's session file, and the newer attempts it skipped with why each was skipped.
 */
export type ChosenSession = {
  /**
   The session file the newest attempt that has one wrote.
   */
  readonly sessionFile: string;

  /**
   One line for each newer attempt that has no session, naming the attempt and why it was skipped.
   */
  readonly skipped: readonly string[];
};

/**
 One run folder's summary, or why it holds none.
 */
type AttemptSummaryText = {
  /**
   The summary's text, when it could be read.
   */
  readonly text?: string;

  /**
   Why the folder holds no readable summary, when it holds none.
   */
  readonly missing?: string;
};

/**
 Why one run folder has no session file to resume, or the session file it has.
 */
type AttemptSession = {
  /**
   The session file, when the attempt has one.
   */
  readonly sessionFile?: string;

  /**
   Why the attempt has no session file, when it has none.
   */
  readonly missing?: string;
};

/**
 Reads one run folder's summary, or says why the folder holds none.

 @param runsFolder - the folder the driver writes one run folder per run into

 @param folder - the run folder's name

 @returns the summary's text, or why it could not be read

 @example
 ```ts
 const read = await summaryTextOfAttempt({ runsFolder: '/runs', folder: 'a-1' },);
 ```
 */
async function summaryTextOfAttempt({
  runsFolder,
  folder,
}: {
  readonly runsFolder: string;
  readonly folder: string;
},): Promise<AttemptSummaryText> {
  try {
    return {
      text: await readOrdinaryFile(join(
        runsFolder,
        folder,
        SUMMARY_FILE_NAME,
      ),),
    };
  }
  catch (error) {
    if ((errorCodeOf(error,) === MISSING_PATH_CODE) || (error instanceof NotAnOrdinaryFileError)) {
      /**
       What the attempted folder holds, which says why no summary is there.
       */
      const entries = await entriesOrNothingIn(join(
        runsFolder,
        folder,
      ),);
      if (entries.includes(REFUSED_START_RECORD_NAME,)) {
        return { missing: `its start was refused (${REFUSED_START_RECORD_NAME}) and it holds no ${SUMMARY_FILE_NAME}`, };
      }
      return {
        missing: (entries.length === 0)
          ? `it holds no ${SUMMARY_FILE_NAME} and nothing else`
          : `it holds no ${SUMMARY_FILE_NAME} (it holds ${entries.join(', ')})`,
      };
    }
    throw error;
  }
}

/**
 Reads the session file one summary's text names, or says why it names none.

 @param shown - the summary's JSON text

 @returns the session file, or why the summary names none

 @example
 ```ts
 const found = sessionInSummaryText('{"sessionStats":{"sessionFile":"/s/a.jsonl"}}');
 ```
 */
function sessionInSummaryText(shown: string,): AttemptSession {
  return (function parseSummary(): AttemptSession {
    try {
      /**
       What the summary parsed as.
       */
      const parsed: unknown = JSON.parse(shown,);
      if (!isRecord(parsed,)) {
        return { missing: `its ${SUMMARY_FILE_NAME} is not a JSON object`, };
      }
      /**
       The summary's fields.
       */
      const { sessionStats, } = fieldsOf(parsed,);
      if (!isRecord(sessionStats,)) {
        return { missing: `its ${SUMMARY_FILE_NAME} names no sessionStats`, };
      }
      /**
       The session file's path.
       */
      const { sessionFile, } = fieldsOf(sessionStats,);
      return ((typeof sessionFile) === 'string')
        ? { sessionFile, }
        : { missing: `its ${SUMMARY_FILE_NAME} names no sessionFile`, };
    }
    catch (_error: unknown) {
      return { missing: `its ${SUMMARY_FILE_NAME} is not JSON`, };
    }
  })();
}

/**
 Says why one run folder has no session file to resume, or nothing when it has one.

 @param runsFolder - the folder the driver writes one run folder per run into

 @param folder - the run folder's name

 @returns the session file, or the reason the attempt holds none

 @example
 ```ts
 const found = await sessionInAttempt({ runsFolder: '/runs', folder: 'a-1' },);
 ```
 */
async function sessionInAttempt({
  runsFolder,
  folder,
}: {
  readonly runsFolder: string;
  readonly folder: string;
},): Promise<AttemptSession> {
  /**
   The summary's text, or why the folder has none.
   */
  const read = await summaryTextOfAttempt({
    runsFolder,
    folder,
  },);
  if (read.text === undefined) {
    return { missing: read.missing ?? `its ${SUMMARY_FILE_NAME} could not be read`, };
  }
  return sessionInSummaryText(read.text,);
}

/**
 Reads the session file of the newest attempt of one run that has one, naming each newer attempt it skipped and why.

 @param runsFolder - the folder the driver writes one run folder per run into

 @param name - the run's full name

 @returns the newest attempt's session file, and one line per skipped attempt

 @throws SendBackOfAnEndedAgentError when no attempt of that name has a session file

 @example
 ```ts
 const chosen = await sessionFileOfNewestRun({ runsFolder: '/runs', name: 'copy-route' },);
 ```
 */
export async function sessionFileOfNewestRun({
  runsFolder,
  name,
}: {
  readonly runsFolder: string;
  readonly name: string;
},): Promise<ChosenSession> {
  /**
   Every attempt of this run, newest first.
   */
  const attempts = await attemptsOfARun({
    runsFolder,
    runName: name,
  },);
  if (attempts.length === 0) {
    throw new SendBackOfAnEndedAgentError(
      `${name} has no run folder in ${runsFolder}, so there is no ended run to send back.`,
    );
  }
  /**
   One line for each newer attempt that holds no session file.
   */
  const skipped: string[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- the attempts are read newest first so the newest one with a session stops the
     search; see doc/lint/sequential-awaits.md. */
  for (const attempt of attempts) {
    /**
     What this attempt holds: a session file, or why it has none.
     */
    const found = await sessionInAttempt({
      runsFolder,
      folder: attempt.folder,
    },);
    if (found.sessionFile !== undefined) {
      return {
        sessionFile: found.sessionFile,
        skipped,
      };
    }
    skipped.push(`skipped attempt ${attempt.folder}: ${found.missing ?? `it holds no session file`}`,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  throw new SendBackOfAnEndedAgentError(
    `${name} has no attempt with a session in ${runsFolder}: ${skipped.join('; ')}.`,
  );
}

//endregion The run's key, session and branch

//region The brief and the launch unit

/**
 Reads where the whole brief of a brief file is written: beside it, with its `.md` extension replaced or `.whole.md` added.

 @param briefFile - the file holding the new brief's title and task

 @returns the whole brief's path

 @example
 ```ts
 const whole = wholeBriefFileOf('/state/continue.md',);
 ```
 */
export function wholeBriefFileOf(briefFile: string,): string {
  return briefFile.endsWith(MARKDOWN_EXTENSION,)
    ? `${briefFile.slice(
      0,
      -MARKDOWN_EXTENSION.length,
    )}${WHOLE_BRIEF_EXTENSION}`
    : `${briefFile}${WHOLE_BRIEF_EXTENSION}`;
}

/**
 Wraps a new brief's title and body in the head and tail every brief carries.

 @param brief - the new brief's text, whose first line is its title

 @param head - the head every brief carries

 @param tail - the tail every brief carries

 @returns the whole brief

 @throws SendBackOfAnEndedAgentError when the brief has no title line or body, or the whole brief lacks the quoted load rule

 @example
 ```ts
 const whole = wholeBriefOf({ brief: '# Continue\n\nFinish the work.\n', head: SEND_BACK_HEAD, tail: SEND_BACK_TAIL },);
 ```
 */
export function wholeBriefOf({
  brief,
  head = SEND_BACK_HEAD,
  tail = SEND_BACK_TAIL,
}: {
  readonly brief: string;
  readonly head?: string;
  readonly tail?: string;
},): string {
  /**
   Where the title's line ends.
   */
  const newline = brief.indexOf('\n',);
  if (newline === (-1)) {
    throw new SendBackOfAnEndedAgentError('the brief holds no second line, so it has no title and body to send back.',);
  }
  /**
   The brief's title, without its Markdown heading.
   */
  const title = brief.slice(
    0,
    newline,
  );
  /**
   The brief's own task text.
   */
  const body = brief.slice(newline + 1,)
    .trim();
  if ((title.trim() === '') || (body === '')) {
    throw new SendBackOfAnEndedAgentError('the brief holds no title or no task text, so there is nothing to send back.',);
  }
  /**
   The whole brief, in the shape every brief of the session is sent in.
   */
  const text = `${title}\n\n${head}\n## The task\n\n${body}\n\nMerge \`main\` into your branch first. Write the whole report as your last message.\n\n${tail}`;
  if (!text.includes(SYNTHETIC_LOAD_MARKER,)) {
    throw new SendBackOfAnEndedAgentError(
      'the whole brief lacks the quoted ban on synthetic host load, so a run would read a brief without it.',
    );
  }
  return text;
}

//endregion The brief and the launch unit

//region The state files a send-back clears

/**
 Reads a word file's text, or {@link NO_WORD_FILE} when it is not there yet.

 @param file - the word file's path

 @returns its text, or the symbol

 @example
 ```ts
 const text = await wordFileTextOrNothing('/state/handled.txt',);
 ```
 */
async function wordFileTextOrNothing(file: string,): Promise<string | typeof NO_WORD_FILE> {
  try {
    return await readOrdinaryFile(file,);
  }
  catch (error) {
    // A file the session has not written yet holds no key, which is the state a first send-back meets.
    if ((errorCodeOf(error,) === MISSING_PATH_CODE) || (error instanceof NotAnOrdinaryFileError)) {
      return NO_WORD_FILE;
    }
    throw error;
  }
}

/**
 Says whether a line of a state file names one key, whether it holds the key alone or a handled entry naming a run folder.

 @param line - one line of the state file

 @param key - the key to look for

 @returns whether the line names that key

 @example
 ```ts
 const names = lineNamesKey({ line: 'copy-route\tcopy-route-1', key: 'copy-route' },);
 ```
 */
function lineNamesKey({
  line,
  key,
}: {
  readonly line: string;
  readonly key: string;
},): boolean {
  if (line === '') {
    return false;
  }
  if (line.includes(HANDLED_RUN_SEPARATOR,)) {
    /**
     The key the handled entry names, before its run folder.
     */
    const entryKey = keyInStateLine(line,);
    return (entryKey === key) || (keyOfRunName({ name: entryKey, },) === key);
  }
  return wordsInProse(line,)
    .some(function isTheKey(word,) {
      return (word === key) || (keyOfRunName({ name: word, },) === key);
    },);
}

/**
 Removes one key from a file of keys, keeping every other line as it was, writes the result whole by renaming a new file into
 place, and leaves a missing file alone.

 @param file - the file of words

 @param key - the key to remove

 @example
 ```ts
 await removeKeyFromWordFile({ file: '/state/handled.txt', key: 'a-run', },);
 ```
 */
export async function removeKeyFromWordFile({
  file,
  key,
}: {
  readonly file: string;
  readonly key: string;
},): Promise<void> {
  /**
   The file's text, or nothing for a file not written yet.
   */
  const text = await wordFileTextOrNothing(file,);
  if (text === NO_WORD_FILE) {
    return;
  }
  /**
   The lines that are not the key.
   */
  const kept = text.split(
    '\n',
  )
    .filter(function isNotTheKey(line,) {
      return (line !== '') && (!lineNamesKey({
        line,
        key,
      },));
    },);
  /**
   The file written beside the state file, so no reader sees half of it.
   */
  const candidate = `${file}.${String(pid,)}`;
  await writeFile(
    candidate,
    `${kept.join('\n',)}\n`,
    { encoding: 'utf8', },
  );
  await rename(
    candidate,
    file,
  );
}

/**
 Reads the line a send-back prints once it asked the manager for the launch unit.

 @param branch - the branch the agent goes back to

 @param turnCap - the cap the new attempt gets

 @param status - the status the launch unit's systemd-run ended with

 @param stderr - what the launch unit's systemd-run complained about

 @returns the line

 @example
 ```ts
 const line = sentBackLineOf({ branch: 'feat/a', turnCap: 500, status: 0, stderr: '' },);
 ```
 */
export function sentBackLineOf({
  branch,
  turnCap,
  status,
  stderr,
}: {
  readonly branch: string;
  readonly turnCap: number;
  readonly status: number;
  readonly stderr: string;
},): string {
  /**
   The head of the standard error this line keeps.
   */
  const complaint = stderr.trim()
    .slice(
    0,
    LAUNCH_STDERR_CHARACTERS,
    );
  return `sent back to ${branch} | turn cap ${String(turnCap,)} | exit ${String(status,)}${(complaint === '') ? '' : ` ${complaint}`}`;
}

//endregion The state files a send-back clears
