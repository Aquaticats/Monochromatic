/**
 The file one run's folder holds about the commands its driver ended, in lines the extension Pi loads reads back.

 The driver writes a line before it ends a process, so a tool result that comes back afterwards finds the sentence its extension
 hands the agent without a second channel between the two processes. A file of one JSON line per ended command is that channel: it
 is in the run's own folder, and no value of the secret environment ever passes through it because the fields are the command the
 agent wrote, the call's identifier, and the times the driver measured.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import type { EndedCommand, } from './driver-types.ts';
import { errorCodeOf, } from './error-code-of.ts';
import {
  isRecord,
  textOf,
} from './read-pi-fields.ts';

//region Constants

/**
 The name of the file, in a run's folder, that holds one line per command the driver ended.
 */
export const ENDED_COMMAND_FILE_NAME = 'ended-commands.jsonl';

/**
 The variable the driver puts in its Pi's environment, holding the path of that file, which the extension Pi loads reads.
 */
export const ENDED_COMMAND_NOTICE_VARIABLE = 'MONOCHROMATIC_RUN_ENDED_COMMANDS';

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 The message a JSON read gives for a line that is not one JSON value.
 */
const SYNTAX_ERROR_NAME = 'SyntaxError';

/**
 The answer for a line that held no JSON value, as a symbol so no parsed value can be mistaken for it.
 */
const NO_JSON_IN_THAT_LINE: unique symbol = Symbol('that line held no JSON value this code can read',);

//endregion Constants

//region Where the file is and what names it

/**
 The path of the file one run writes its ended commands to.

 @param runFolder - the folder this run writes

 @returns the file's path

 @example
 ```ts
 const file = endedCommandsFileIn({ runFolder: '/runs/a-1', });
 ```
 */
export function endedCommandsFileIn({ runFolder, }: { readonly runFolder: string },): string {
  return join(
    runFolder,
    ENDED_COMMAND_FILE_NAME,
  );
}

/**
 Reads the path the driver wrote into Pi's environment, when it wrote one.

 @param environment - Pi's environment

 @returns the file's path, or no file when this Pi was handed none

 @example
 ```ts
 const { file } = endedCommandsFileOfPiEnvironment({ environment: process.env, });
 ```
 */
export function endedCommandsFileOfPiEnvironment({
  environment,
}: {
  readonly environment: Readonly<NodeJS.ProcessEnv>;
},): { readonly file?: string } {
  /**
   What the driver put in the environment.
   */
  const named = environment[ENDED_COMMAND_NOTICE_VARIABLE];
  return ((named === undefined) || (named === '')) ? {} : { file: named, };
}

//endregion Where the file is and what names it

//region Writing and reading one line

/**
 Builds the line the driver appends for one ended command.

 @param ended - what the driver measured and names

 @returns the line, with its line ending

 @example
 ```ts
 const line = lineOfEndedCommand({ ended, });
 ```
 */
export function lineOfEndedCommand({ ended, }: { readonly ended: EndedCommand },): string {
  return `${JSON.stringify(ended,)}\n`;
}

/**
 Reads a whole number out of a parsed line, or nothing when the field holds no finite number.

 @param value - the field's value, of any shape

 @returns the number, or no number
 */
function finiteNumberOf(value: unknown,): { readonly number?: number } {
  return (((typeof value) === 'number') && Number.isFinite(value,)) ? { number: value, } : {};
}

/**
 Parses one line as JSON, or answers the symbol saying it held none this code can read.

 @param line - the line of the file

 @returns what the line parsed to, or {@link NO_JSON_IN_THAT_LINE}

 @throws the error JSON parsing gave, other than that the text is not JSON
 */
function parsedJsonOfLine({ line, }: { readonly line: string },): unknown {
  try {
    return JSON.parse(line,);
  }
  catch (error) {
    // A line cut in half by a kill is no ended command this extension can use, and a parser failure of another kind is not this
    // code's to swallow.
    if (Error.isError(error,) && (error.name === SYNTAX_ERROR_NAME)) {
      return NO_JSON_IN_THAT_LINE;
    }
    throw error;
  }
}

/**
 Reads one line of the file into the ended command it holds.

 @param line - one line of the file

 @returns the ended command, or no ended command for a line that is blank, malformed or names no whole one

 @example
 ```ts
 const { ended } = endedCommandOfLine({ line: '{"tool":"bash"}', });
 ```
 */
export function endedCommandOfLine({ line, }: { readonly line: string },): { readonly ended?: EndedCommand } {
  if (line.trim() === '') {
    return {};
  }
  /**
   What the line parsed to.
   */
  const parsed = parsedJsonOfLine({ line, },);
  if (((typeof parsed) === 'symbol') || (!isRecord(parsed,))) {
    return {};
  }
  /**
   The fields the sentence and the summary need, read one at a time.
   */
  const tool = textOf(parsed.tool,);
  /**
   The call's identifier.
   */
  const toolCallId = textOf(parsed.toolCallId,);
  /**
   The command the agent wrote.
   */
  const command = textOf(parsed.command,);
  /**
   The process number of the command's root.
   */
  const rootPid = finiteNumberOf(parsed.rootPid,);
  /**
   How long the call had been open when it was ended.
   */
  const openMilliseconds = finiteNumberOf(parsed.openMilliseconds,);
  /**
   How long nothing wrote a byte.
   */
  const idleMilliseconds = finiteNumberOf(parsed.idleMilliseconds,);
  /**
   The idle limit it was ended on.
   */
  const limitMilliseconds = finiteNumberOf(parsed.limitMilliseconds,);
  if (
    (tool === '')
      || (toolCallId === '')
      || (command === '')
      || (rootPid.number === undefined)
      || (openMilliseconds.number === undefined)
      || (idleMilliseconds.number === undefined)
      || (limitMilliseconds.number === undefined)
  ) {
    return {};
  }
  return {
    ended: {
      tool,
      toolCallId,
      command,
      rootPid: rootPid.number,
      openMilliseconds: openMilliseconds.number,
      idleMilliseconds: idleMilliseconds.number,
      limitMilliseconds: limitMilliseconds.number,
    },
  };
}

/**
 Reads a file's text when it is there, or the symbol saying it is not there yet.

 @param file - the file to read

 @returns its text, or {@link NO_JSON_IN_THAT_LINE} when it is not there

 @throws the error the read gave, other than that the file is not there
 */
async function textOfFileWhenThere(file: string,): Promise<string | typeof NO_JSON_IN_THAT_LINE> {
  try {
    return await readFile(
      file,
      'utf8',
    );
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return NO_JSON_IN_THAT_LINE;
    }
    throw error;
  }
}

/**
 Finds the ended command of one tool call in the file the driver wrote, if the driver wrote one for it.

 @param file - the file the driver appends its lines to

 @param toolCallId - the call's identifier in Pi

 @returns the ended command, or no ended command when the file holds none for this call or is not there yet

 @throws the error the file gave, other than that it is not there

 @example
 ```ts
 const { ended } = await endedCommandOfCall({ file: '/runs/a-1/ended-commands.jsonl', toolCallId: 'call-1' });
 ```
 */
export async function endedCommandOfCall({
  file,
  toolCallId,
}: {
  readonly file: string;
  readonly toolCallId: string;
},): Promise<{ readonly ended?: EndedCommand }> {
  /**
   What the file holds.
   */
  const text = await textOfFileWhenThere(file,);
  if ((typeof text) === 'symbol') {
    return {};
  }
  /**
   The line of the call the driver ended, when the file holds one.
   */
  const line = text.split('\n',)
    .find(function isTheCallsLine(candidate,) {
      return endedCommandOfLine({ line: candidate, },)
        .ended
        ?.toolCallId
        === toolCallId;
    },);
  return (line === undefined) ? {} : endedCommandOfLine({ line, },);
}

//endregion Writing and reading one line
