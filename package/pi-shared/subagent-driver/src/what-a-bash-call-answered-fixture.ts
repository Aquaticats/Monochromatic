/**
 What one `bash` call answered, read in the shape an agent receives it, and the processes a call leaves under the folder it ran in.

 Kept apart from the tests that read it so two files of this package read one call the same way: the file about the input a call's
 shell finds, and the file about the standard error it cannot read.

 @module
 */

import {
  readdir,
  readFile,
  readlink,
} from 'node:fs/promises';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

//region Logger

/**
 Logger root for this fixture, which says at debug what a scan of the process table skipped.

 @example
 ```ts
 const child = tagged({ tag: readHeld.name, l });
 ```
 */
const l = tagged({ tag: 'what-a-bash-call-answered', },);

//endregion Logger

//region What a call answered

/**
 Something a read was for, which says whether it was there rather than carrying a nullish union.
 */
export type Held<Value> = {
  readonly held: true;
  readonly value: Value;
} | { readonly held: false; };

/**
 The three fields Pi writes of one call's answer, read off a record before anything is asked of them.
 */
export type AnswerOfACall = {
  /**
   The answer's content blocks, or what the record held in their place.
   */
  readonly content: unknown;

  /**
   Whether Pi recorded the call as failed.
   */
  readonly isError: unknown;

  /**
   The machine-readable result Pi keeps beside the text, which a command's own status is in.
   */
  readonly structuredContent: unknown;
};

/**
 What one call answered with.
 */
export type AnsweredBashCall = {
  /**
   What Pi keeps of the call: the command's output, or a refusal's words.
   */
  readonly text: string;

  /**
   Whether Pi recorded the call as failed.
   */
  readonly isError: boolean;

  /**
   The status the command ended with, or that Pi's answer carried none.
   */
  readonly exitCode: Held<number>;
};

/**
 Reads the three fields of a call's answer off a record Pi wrote, without assuming what the record holds.

 @param result - the record's `result`, whose shape this reads before it is used

 @param isError - the record's own failure flag

 @returns the fields, each as the record gave it or as nothing at all

 @example
 ```ts
 const answer = answerOfACallRecord({ result: record.result, isError: record.isError, });
 ```
 */
export function answerOfACallRecord({
  result,
  isError,
}: {
  readonly result: unknown;
  readonly isError: unknown;
},): AnswerOfACall {
  if ((typeof result) !== 'object') {
    return {
      content: undefined,
      isError,
      structuredContent: undefined,
    };
  }
  if (result === null) {
    return {
      content: undefined,
      isError,
      structuredContent: undefined,
    };
  }
  /**
   The record's own answer, whose fields this answer carries on.
   */
  const answer: {
    readonly content?: unknown;
    readonly structuredContent?: unknown;
  } = result;
  return {
    content: answer.content,
    isError,
    structuredContent: answer.structuredContent,
  };
}

/**
 Reads the text Pi keeps of a call's answer, which is the first block of the record's content.

 @param content - the answer's content blocks

 @returns the text, or that the answer held no text block

 @example
 ```ts
 const text = textOfACallAnswer({ content: [{ type: 'text', text: 'hi', },], });
 ```
 */
export function textOfACallAnswer({ content, }: { readonly content: unknown },): Held<string> {
  if (!Array.isArray(content,)) {
    return { held: false, };
  }
  /**
   The first block, which is where Pi keeps a call's answer.
   */
  const first: unknown = content[0];
  if ((typeof first) !== 'object') {
    return { held: false, };
  }
  if (first === null) {
    return { held: false, };
  }
  /**
   What that block says.
   */
  const { text, }: {
    readonly text?: unknown;
  } = first;
  if ((typeof text) !== 'string') {
    return { held: false, };
  }
  return {
    held: true,
    value: text,
  };
}

/**
 Reads the status Pi kept of a call, which only an answer carrying structured content has.

 @param structuredContent - the answer's machine-readable result

 @returns the status, or that the answer carried none

 @example
 ```ts
 const status = exitCodeOf({ structuredContent: { exit_code: 7, }, });
 ```
 */
export function exitCodeOf({ structuredContent, }: { readonly structuredContent: unknown },): Held<number> {
  if ((typeof structuredContent) !== 'object') {
    return { held: false, };
  }
  if (structuredContent === null) {
    return { held: false, };
  }
  /**
   The status Pi keeps for a programmatic caller.
   */
  const { exit_code: exitCode, }: {
    readonly exit_code?: unknown;
  } = structuredContent;
  if ((typeof exitCode) !== 'number') {
    return { held: false, };
  }
  return {
    held: true,
    value: exitCode,
  };
}

/**
 Reads what Pi kept of the call off the answer the call ended with.

 @param answer - the call's three fields, as the record gave them

 @returns the text, whether Pi recorded a failure, and the status the command ended with

 @throws Error when the answer carries no text, which is a shape Pi's bash tool does not write

 @example
 ```ts
 const kept = keptOfTheCall(answerOfACallRecord({ result: record.result, isError: record.isError, }),);
 ```
 */
export function keptOfTheCall(answer: AnswerOfACall,): AnsweredBashCall {
  /**
   The text of the answer, if the answer holds one.
   */
  const text = textOfACallAnswer({ content: answer.content, },);
  if (!text.held) {
    throw new Error('the call ended with a result holding no text block',);
  }
  return {
    text: text.value,
    isError: answer.isError === true,
    exitCode: exitCodeOf({ structuredContent: answer.structuredContent, },),
  };
}

//endregion What a call answered

//region The processes a call leaves

/**
 Says whether a process table entry names a process, which is what an all-digit name is.

 A string scan rather than a regular expression, so nothing here can backtrack on the size of the table.

 @param entry - one entry of the process table's folder

 @returns whether that entry is a process

 @example
 ```ts
 const isAProcess = isAProcessNumber({ entry: '153580', });
 ```
 */
export function isAProcessNumber({ entry, }: { readonly entry: string },): boolean {
  if (entry === '') {
    return false;
  }
  for (const character of entry) {
    if ((character < '0') || (character > '9')) {
      return false;
    }
  }
  return true;
}

/**
 The line one process is read as, or that it ended while it was read.

 @param pid - the process's number, as the process table's folder named it

 @param folder - the folder the call ran in, which the process must be working in

 @returns the line, or that this process is not one of the call's

 @example
 ```ts
 const line = await lineOfOneProcess({ pid: '153580', folder: '/tmp/call', });
 ```
 */
async function lineOfOneProcess({
  pid,
  folder,
}: {
  readonly pid: string;
  readonly folder: string;
},): Promise<Held<string>> {
  /**
   The folder this process works in, which is the one test of whether it is the call's.
   */
  const working = await readHeld({
    path: `/proc/${pid}/cwd`,
    read: readALink,
  },);
  if (!working.held) {
    return { held: false, };
  }
  if (working.value !== folder) {
    return { held: false, };
  }
  /**
   What this process was started as, which says which program of the call it is.
   */
  const commandLine = await readHeld({
    path: `/proc/${pid}/cmdline`,
    read: readFileText,
  },);
  if (!commandLine.held) {
    return { held: false, };
  }
  /**
   What the process was started as, with the separators a command line carries in place of its arguments' ends.
   */
  const line = commandLine.value
    .split('\0',)
    .join(' ',)
    .trim();
  return {
    held: true,
    value: `${pid} ${line}`,
  };
}

/**
 Reads one text of the process table, saying so when the process it belongs to has ended.

 @param path - the file to read, under `/proc/<pid>`

 @param read - how that file is read

 @returns what it said, or that the process was gone

 @example
 ```ts
 const commandLine = await readHeld({ path: '/proc/1/cmdline', read: readFileText, });
 ```
 */
async function readHeld({
  path,
  read,
}: {
  readonly path: string;
  readonly read: (path: string,) => Promise<string>;
},): Promise<Held<string>> {
  try {
    return {
      held: true,
      value: await read(path,),
    };
  }
  catch (error) {
    // A process that ended while this scan ran has nothing left to read, and one of those is not a failure of the scan.
    tagged({
      tag: readHeld.name,
      l,
    },)
      .debug(`a process ended while it was read: ${caughtValueText(error,)}`,);
    return { held: false, };
  }
}

/**
 Reads one symbolic link of the process table.

 @param path - the link

 @returns what it points at

 @example
 ```ts
 const working = await readALink('/proc/1/cwd');
 ```
 */
function readALink(path: string,): Promise<string> {
  return readlink(path,);
}

/**
 Reads one file of the process table as text.

 @param path - the file

 @returns its contents

 @example
 ```ts
 const commandLine = await readFileText('/proc/1/cmdline');
 ```
 */
function readFileText(path: string,): Promise<string> {
  return readFile(
    path,
    'utf8',
  );
}

/**
 The processes a call left under one folder, read from `/proc` by the folder each one works in: a test gives every call a folder of
 its own, so this is what a call of that test started and no other.

 `ps` cannot answer this, because it does not report a process's working folder, and an environment read is forbidden here; the
 descriptor `/proc/<pid>/cwd` names exactly the folder a program was started in.

 @param folder - the folder the call ran in, which is the one a test made for it

 @returns one line per process still under that folder, naming its number and its command line

 @example
 ```ts
 const left = await processesUnder({ folder: '/tmp/call', });
 ```
 */
export async function processesUnder({ folder, }: { readonly folder: string },): Promise<readonly string[]> {
  /**
   Every entry of the process table, which is one folder per process.
   */
  const entries = await readdir('/proc',);
  /**
   One line per process under that folder, and nothing for a process that is not one of them or ended while this scan ran: each
   entry is read on its own so one ending process does not fail the scan.
   */
  const held = await Promise.all(
    entries
      .filter(function isAProcess(entry: string,) {
        return isAProcessNumber({ entry, },);
      },)
      .map(function readOneProcess(pid: string,) {
        return lineOfOneProcess({
          pid,
          folder,
        },);
      },),
  );
  return held.flatMap(function lineOrNothing(line: Held<string>,) {
    if (!line.held) {
      return [];
    }
    return [line.value,];
  },);
}

//endregion The processes a call leaves
