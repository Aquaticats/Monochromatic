/**
 What one `bash` call of Pi's own tool answered, read in the shape an agent receives it, and the processes a call leaves under the
 folder it ran in.

 Kept apart from the tests that read it so two files of this package read one call the same way: the file about the input a call's
 shell finds, and the file about the standard error it cannot read.

 @module
 */

import {
  readdir,
  readFile,
  readlink,
} from 'node:fs/promises';

//region What a call answered

/**
 Something a call's record was read for, which says whether it was there rather than carrying a nullish union.
 */
export type Held<Value> = { readonly held: true; readonly value: Value } | { readonly held: false };

/**
 What one call answered with, which is what Pi keeps of it.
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
   The status the command ended with, which Pi keeps as a structured field.
   */
  readonly exitCode: number | undefined;
};

/**
 Reads the text Pi keeps of a call's answer, which is the first block of the record's content.

 @param answer - the record's `result`, whose shape this reads before it is used

 @returns the text, or that the answer held no text block
 */
export function textOfACallAnswer(answer: unknown,): Held<string> {
  if ((typeof answer) !== 'object') {
    return { held: false, };
  }
  if (answer === null) {
    return { held: false, };
  }
  /**
   The content blocks of the answer, which every call of Pi's bash tool writes.
   */
  const blocks: unknown = (answer as { readonly content?: unknown }).content;
  if (!Array.isArray(blocks,)) {
    return { held: false, };
  }
  /**
   The first block, which is where Pi keeps a call's answer.
   */
  const first: unknown = blocks[0];
  if ((typeof first) !== 'object') {
    return { held: false, };
  }
  if (first === null) {
    return { held: false, };
  }
  /**
   What that block says.
   */
  const text: unknown = (first as { readonly text?: unknown }).text;
  if ((typeof text) !== 'string') {
    return { held: false, };
  }
  return { held: true, value: text, };
}

/**
 Reads what Pi kept of the call off the answer the call ended with.

 @param answered - the call's result, whose content and error flag Pi writes together

 @returns the text, whether Pi recorded a failure, and the status the command ended with

 @throws Error when the answer carries no text, which is a shape Pi's bash tool does not write
 */
export function keptOfTheCall(answered: {
  readonly content: unknown;
  readonly isError: unknown;
  readonly structuredContent?: unknown;
},): AnsweredBashCall {
  /**
   The text of the answer, if the answer holds one.
   */
  const text = textOfACallAnswer({ content: answered.content, },);
  if (!text.held) {
    throw new Error('the call ended with a result holding no text block',);
  }
  /**
   The status the command ended with, which Pi keeps beside its text for a programmatic caller.
   */
  const exitCode: unknown = (typeof answered.structuredContent === 'object' && answered.structuredContent !== null)
    ? (answered.structuredContent as { readonly exit_code?: unknown }).exit_code
    : undefined;
  return {
    text: text.value,
    isError: answered.isError === true,
    exitCode: (typeof exitCode === 'number') ? exitCode : undefined,
  };
}

//endregion What a call answered

//region The processes a call leaves

/**
 The processes a call left under one folder, read from `/proc` by the folder each one works in: a test gives every call a folder of
 its own, so this is what a call of that test started and no other.

 `ps` cannot answer this, because it does not report a process's working folder, and an environment read is forbidden here; the
 descriptor `/proc/<pid>/cwd` names exactly the folder a program was started in.

 @param folder - the folder the call ran in, which is the one a test made for it

 @returns one line per process still under that folder, naming its number and its command line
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
  const rows = await Promise.all(entries
    .filter(function isAProcessNumber(entry: string,) {
      return /^\d+$/u.test(entry,);
    },)
    .map(async function lineOfOneProcess(entry: string,) {
      /**
       The folder this process works in, when it is still there.
       */
      let working: string;
      try {
        working = await readlink(`/proc/${entry}/cwd`,);
      }
      catch {
        return undefined;
      }
      if (working !== folder) {
        return undefined;
      }
      /**
       What this process was started as, which says which program of the call it is.
       */
      let commandLine: string;
      try {
        commandLine = await readFile(`/proc/${entry}/cmdline`, 'utf8',);
      }
      catch {
        return undefined;
      }
      return `${entry} ${commandLine.replaceAll('\0', ' ',).trim()}`;
    },),);
  return rows.filter(function isALine(row: string | undefined,): row is string {
    return row !== undefined;
  },);
}

//endregion The processes a call leaves
