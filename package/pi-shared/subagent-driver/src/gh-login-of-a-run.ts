/**
 What one run folder says about whether the `gh issue view` the check after a merge asked inside that run reached GitHub with the
 run's login: the verdict the check reads, and the sentence it refuses with when it did not.

 The stand-in Pi writes `gh-login.json` under the run's temporary folder, holding the status and both streams of the command. A
 verdict that passes names that file and the issue number it read; a refusal names the file and what it held, so a reader sees
 whether `gh` had no login, found no issue, or never wrote a record at all.

 @module
 */

import { join, } from 'node:path';
import { errorCodeOf, } from './error-code-of.ts';
import { readOrdinaryFile, } from './read-ordinary-file.ts';
import {
  isRecord,
  textOf,
} from './read-pi-fields.ts';
import { TEMPORARY_FOLDER_NAME, } from './temporary-folder-of-a-run.ts';
import { GH_LOGIN_FILE_NAME, } from './what-the-stand-in-pi-of-a-check-answers.ts';

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 How many characters of a stream a refusal quotes.
 */
const QUOTED_TEXT_CHARACTERS = 300;

/**
 What one run folder says about the `gh` login its stand-in Pi used.

 @example
 ```ts
 const verdict = await ghLoginOfARunFolder({ runFolder: '/runs/a-1', expectedIssue: '6998', },);
 ```
 */
export type GhLoginVerdict =
  /**
   The run's `gh` reached the issue, so the run has a login.
   */
  | {
    readonly loggedIn: true;

    /**
     The sentence naming the file this verdict was read from and what it held.
     */
    readonly evidence: string;
  }
    /**
     The run's `gh` did not reach the issue, so the check refuses it.
     */
    | {
      readonly loggedIn: false;

      /**
       The sentence naming the file this verdict was read from and what it held.
       */
      readonly refusal: string;
    };

/**
 One value parsed from JSON, or the sentence a refusal names.

 @example
 ```ts
 const parsed = parseJsonOf({ text: '{"number":6998}', what: 'the answer' });
 ```
 */
type JsonReading =
  | {
    readonly parsed: true;
    readonly value: unknown;
  }
    | {
      readonly parsed: false;
      readonly refusal: string;
    };

/**
 One text file read, or the sentence a refusal names for its absence.

 @example
 ```ts
 const read = { read: true, text: '{}' } as const;
 ```
 */
type TextReading =
  | {
    readonly read: true;
    readonly text: string;
  }
    | {
      readonly read: false;
      readonly refusal: string;
    };

/**
 Reads one text file whose absence a refusal names rather than throwing.

 @param file - the file to read

 @param missingRefusal - the sentence a missing file refuses with

 @returns the text, or the sentence for a missing file

 @throws the error the read gives for a reason other than the file being missing

 @example
 ```ts
 const text = await readTextOf({ file: '/runs/a-1/gh-login.json', missingRefusal: 'it is not there', });
 ```
 */
async function readTextOf({
  file,
  missingRefusal,
}: {
  readonly file: string;
  readonly missingRefusal: string;
},): Promise<TextReading> {
  try {
    return {
      read: true,
      text: await readOrdinaryFile(file,),
    };
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return {
        read: false,
        refusal: missingRefusal,
      };
    }
    throw error;
  }
}

/**
 Parses one text as JSON, or says what the refusal names when it holds none.

 @param text - the text to parse

 @param refusalBeforeText - what the refusal says before the text it quotes

 @returns the parsed value, or the refusal

 @example
 ```ts
 const parsed = parseJsonOf({ text: '{}', refusalBeforeText: 'it holds no JSON', });
 ```
 */
function parseJsonOf({
  text,
  refusalBeforeText,
}: {
  readonly text: string;
  readonly refusalBeforeText: string;
},): JsonReading {
  try {
    return {
      parsed: true,
      value: JSON.parse(text,),
    };
  }
  catch (error) {
    if (error instanceof SyntaxError) {
      /**
       The start of the text the refusal quotes.
       */
      const shown = text.slice(
        0,
        QUOTED_TEXT_CHARACTERS,
      );
      return {
        parsed: false,
        refusal: `${refusalBeforeText}: ${JSON.stringify(shown,)}`,
      };
    }
    throw error;
  }
}

/**
 Reads the `gh-login.json` one run's stand-in Pi wrote, and says whether its `gh` reached the issue with the run's login.

 @param runFolder - the folder the launcher made for the run

 @param expectedIssue - the issue number the check asked for, which the answer must name

 @returns the verdict, whose sentence names the file it read and what that file held

 @throws Error when the record is there and cannot be read for a reason other than being missing or holding no JSON

 @example
 ```ts
 const verdict = await ghLoginOfARunFolder({ runFolder: '/runs/a-1', expectedIssue: '6998', },);
 ```
 */
export async function ghLoginOfARunFolder({
  runFolder,
  expectedIssue,
}: {
  readonly runFolder: string;

  /**
   The issue number the check asked for.
   */
  readonly expectedIssue: string;
},): Promise<GhLoginVerdict> {
  /**
   The file the stand-in Pi wrote its answer into.
   */
  const file = join(
    runFolder,
    TEMPORARY_FOLDER_NAME,
    GH_LOGIN_FILE_NAME,
  );
  /**
   What reading the file answered.
   */
  const read = await readTextOf({
    file,
    missingRefusal: `${file} is not there, so the run's Pi never wrote what its gh issue view answered, and this check cannot say the run has a login`,
  },);
  if (!read.read) {
    return {
      loggedIn: false,
      refusal: read.refusal,
    };
  }
  /**
   The record the file holds.
   */
  const answer = parseJsonOf({
    text: read.text,
    refusalBeforeText: `${file} holds no JSON this check can read, so the run's gh issue view answered nothing this check can weigh`,
  },);
  if (!answer.parsed) {
    return {
      loggedIn: false,
      refusal: answer.refusal,
    };
  }
  if (!isRecord(answer.value,)) {
    return {
      loggedIn: false,
      refusal: `${file} holds no object this check can read, so the run's gh issue view answered nothing this check can weigh`,
    };
  }
  /**
   The status the command ended with, and both streams it wrote.
   */
  const {
    status,
    stdout: rawStdout,
    stderr: rawStderr,
  } = answer.value;
  /**
   What the command printed on its standard output, as text.
   */
  const stdout = textOf(rawStdout,);
  /**
   What the command complained with on its standard error, as text.
   */
  const stderr = textOf(rawStderr,);
  /**
   The start of the standard output a refusal quotes.
   */
  const shownStdout = JSON.stringify(
    stdout.slice(
      0,
      QUOTED_TEXT_CHARACTERS,
    ),
  );
  /**
   The start of the error stream a refusal quotes.
   */
  const shownStderr = JSON.stringify(
    stderr.slice(
      0,
      QUOTED_TEXT_CHARACTERS,
    ),
  );
  /**
   The tails of both streams a refusal quotes.
   */
  const quotedStreams = `stdout ${shownStdout} stderr ${shownStderr}`;
  if (status !== 0) {
    return {
      loggedIn: false,
      refusal: `${file} holds a gh issue view that ended with status ${String(status,)}: ${quotedStreams}`,
    };
  }
  /**
   The JSON the command printed, which its `--json number` answer is.
   */
  const printed = parseJsonOf({
    text: stdout,
    refusalBeforeText: `${file} holds a gh issue view whose standard output was no JSON this check can read`,
  },);
  if (!printed.parsed) {
    return {
      loggedIn: false,
      refusal: printed.refusal,
    };
  }
  /**
   The parsed output object, when it is one.
   */
  const printedValue = printed.value;
  /**
   The issue number the answer names, as text, or nothing when it names none: `gh --json number` prints it as a JSON number, and a
   stand-in may print it as a string.
   */
  const named = isRecord(printedValue,) ? printedValue.number : undefined;
  /**
   The issue number the answer names, or empty text when it names none.
   */
  const number = (((typeof named) === 'number') || ((typeof named) === 'string')) ? String(named,) : '';
  if (number !== expectedIssue) {
    return {
      loggedIn: false,
      refusal: `${file} holds a gh issue view whose output named issue ${((number === '') ? 'none' : number)} instead of ${expectedIssue}: ${quotedStreams}`,
    };
  }
  return {
    loggedIn: true,
    evidence: `${file} holds gh issue view of issue ${number} answering ${JSON.stringify(stdout.trim(),)}, so the run's gh reached GitHub with its login`,
  };
}
