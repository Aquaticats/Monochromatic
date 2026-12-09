/**
 The extension a run's Pi loads before it takes a prompt: a `bash` call's standard error is a regular file instead of the tool's
 socket, and the words the command wrote there are put back into the call's result, before the line the tool adds for its status.

 The state it answers, measured on 2026-12-08 and again on the branch of this round: Pi's `bash` tool spawns its shell with
 `stdio: [commandFromStdin ? "pipe" : "ignore", "pipe", "pipe"]` (`dist/core/tools/bash.js:82` of the installed
 `@earendil-works/pi-coding-agent` 1.8.0), and on Linux each of those two pipes is a socket pair
 (`uv__process_init_stdio` in libuv's `src/unix/process.c` calls `uv_socketpair(SOCK_STREAM, 0, fds, 0, 0)`), so a command's standard
 error is a stream both ends may read and nothing ever writes to the command's end. A program that reaches the end of its input, puts
 its standard error where its input was and waits for that descriptor to become readable waits for ever there: `fill_input_buf` in
 Vim's `src/ui.c` closes descriptor 0, duplicates descriptor 2 onto it, and its read loop waits for readability first, which a
 write-only pipe end never gives it. Vim waited the whole of a real Pi session's call until it was aborted, and one tool call stood for
 seven hours and thirty-six minutes on 2026-12-08.

 A regular file becomes readable at once, so the editor's wait ends, its read meets a bad descriptor, and it exits with its own words
 and status 1; a program that waits with `select(2)` ends the same way. The words the command wrote are read out of the file when the
 call ends, which is a `tool_result` hook Pi runs even for a call that was aborted, a command that ended with its own status, one that
 replaced its shell with `exec`, or one that never wrote a byte.

 What it costs every command: a file in the run's temporary folder for the call's life, its standard error out of the merged stream
 (it reaches the result after the command's output, not interleaved with it), and a standard error with no backpressure, so a command
 that writes without end writes a file without end. What it does not change: the command's own status, its output on descriptor 1,
 and the words themselves, which are the ones it wrote, in the order it wrote them.

 It is a workaround at this package's boundary, never a mend in the tool that owns the state, and the condition that removes it is that
 state itself: the agent program's `bash` tool giving a command a standard error that cannot be read.

 @module
 */

import {
  readFile,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { env, } from 'node:process';
import type {
  ExtensionAPI,
  ToolCallEvent,
  ToolResultEvent,
} from '@earendil-works/pi-coding-agent';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import type {
  ForeignBorrowed,
  ForeignHostCapability,
} from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';

//region Logger

/**
 Logger root for this extension.

 @example
 ```ts
 const child = tagged({ tag: someFunction.name, l });
 ```
 */
const l = tagged({ tag: 'standard-error-of-a-command', },);

//endregion Logger

//region Constants

/**
 The name Pi's own tool carries a shell command, which is the one tool whose standard error this extension moves.
 */
const A_SHELL_COMMAND_TOOL = 'bash';

/**
 The folder a call's standard error file is made in when the run's environment names no temporary folder, which is the folder a
 program of the run would put its own temporary files in.
 */
const A_FOLDER_A_CALL_CAN_ALWAYS_WRITE = '/tmp';

/**
 The beginning of every such file's name, followed by the call's own identifier.
 */
const THE_FILE_OF_ONE_CALLS_STANDARD_ERROR = 'a-commands-standard-error';

/**
 The words Pi adds to a result for the status its command ended with, which the command's own words go above.
 */
const THE_LINE_A_STATUS_STARTS_WITH = 'Command ';

//endregion Constants

//region Types

/**
 What arming this extension needs.
 */
export type ArmingOfTheFileAtACommandsStandardError = {
  /**
   The extension API Pi hands its extensions, which owns what a handler can do with it.
   */
  readonly pi: ForeignHostCapability<ExtensionAPI>;

  /**
   The folder a call's standard error file is made in, which is the run's temporary folder.
   */
  readonly folder: string;
};

//endregion Types

//region The file of one call's standard error

/**
 The file one call's standard error is written to, which is named for the call and nothing else.

 @param toolCallId - the call's own identifier, which Pi gives every call and repeats in no other

 @param folder - the folder the file is made in, which is the run's temporary folder

 @returns the file's path

 @example
 ```ts
 const file = fileOfOneCallsStandardError({ folder: '/tmp', toolCallId: 'tool:1:abc', });
 ```
 */
export function fileOfOneCallsStandardError({
  folder,
  toolCallId,
}: {
  readonly folder: string;
  readonly toolCallId: string;
}): string {
  /**
   The file's own name, which is the prefix and the call's identifier with no character a file name cannot hold.
   */
  const name = `${THE_FILE_OF_ONE_CALLS_STANDARD_ERROR}-${toolCallId.replaceAll(
    ':',
    '-',
  )}`;
  return join(
    folder,
    name,
  );
}

/**
 The command one call runs: the shell line that puts a regular file at the command's standard error, and the command after it.

 Kept apart from the handler that calls it so a test reads the line a call really runs.

 @param command - the command the call asks Pi's `bash` tool to run

 @param file - the file that command's standard error goes to

 @returns the command the shell runs

 @example
 ```ts
 const command = commandWhoseStandardErrorIsAFile({ command: 'cat', file: '/tmp/a-commands-standard-error-1', });
 ```
 */
export function commandWhoseStandardErrorIsAFile({
  command,
  file,
}: {
  readonly command: string;
  readonly file: string;
}): string {
  return `exec 2>>${JSON.stringify(file,)}\n${command}`;
}

/**
 Reads one file whole, saying so when it is not there.

 @param file - the file to read

 @returns what it holds, or that it could not be read

 @example
 ```ts
 const held = await wordsOfOneFile({ file: '/tmp/a-commands-standard-error-1', });
 ```
 */
async function wordsOfOneFile({ file, }: { readonly file: string },): Promise<
  | {
    readonly wrote: true;
    readonly words: string;
  }
    | { readonly wrote: false }
  > {
  try {
    return {
      wrote: true,
      words: await readFile(
        file,
        'utf8',
      ),
    };
  }
  catch (error) {
    // A call whose command wrote no word and a call whose file the run folder has already cleared both end here: neither is a
    // failure, and the file is left to the run folder's own clearing.
    tagged({
      tag: wordsOfOneFile.name,
      l,
    },)
      .debug(`a call's standard error file could not be read: ${caughtValueText(error,)}`,);
    return { wrote: false, };
  }
}

/**
 Reads the words a call's command wrote to its standard error, and removes the file.

 @param file - the file that call's standard error went to

 @returns the words, or nothing when the command wrote none or the file is gone

 @example
 ```ts
 const written = await wordsACommandWroteToItsStandardError({ file: '/tmp/a-commands-standard-error-1', });
 ```
 */
export async function wordsACommandWroteToItsStandardError({ file, }: { readonly file: string },): Promise<
  | {
    readonly wrote: true;
    readonly words: string;
  }
    | { readonly wrote: false }
  > {
  /**
   What the file holds, if it is still there: a call whose command wrote nothing may have left none.
   */
  const held = await wordsOfOneFile({ file, },);
  if (!held.wrote) {
    return { wrote: false, };
  }
  /**
   The words the command wrote, which are read out of the file and then removed with it.
   */
  const { words, } = held;
  try {
    await rm(
      file,
      { force: true, },
    );
  }
  catch (error) {
    tagged({
      tag: wordsACommandWroteToItsStandardError.name,
      l,
    },)
      .warn(`the file a call's standard error went to could not be removed: ${caughtValueText(error,)}`,);
  }
  return {
    wrote: true,
    words,
  };
}

/**
 Puts a command's own words into the answer Pi keeps of the call, above the line Pi adds for the status the command ended with.

 The tool merges the two streams into one text and adds its own line last; a command's standard error now reaches the result here
 instead, so its words stand in one block above that line, in the order the command wrote them.

 @param text - the text Pi keeps of the call

 @param words - what the command wrote to its standard error

 @returns the text with those words above the status line

 @example
 ```ts
 const text = textWithTheCommandsOwnWords({ text: 'out\n\n\nCommand exited with code 7', words: 'a line\n', });
 ```
 */
export function textWithTheCommandsOwnWords({
  text,
  words,
}: {
  readonly text: string;
  readonly words: string;
}): string {
  /**
   Where the block Pi adds for the status begins, which is the last paragraph that starts with its own word for a status.
   */
  const statusAt = text.lastIndexOf(`\n\n${THE_LINE_A_STATUS_STARTS_WITH}`,);
  /**
   What the command said on its standard error, as one block with no trailing newline of its own.
   */
  const block = words.trimEnd();
  /**
   The text Pi kept, without the newlines the tool leaves before its status line.
   */
  const kept = ((statusAt === (-1)) ? text : text.slice(
    0,
    statusAt,
  )).trimEnd();
  /**
   The status line Pi adds, which stands last where it added one.
   */
  const status = ((statusAt === (-1)) ? '' : text.slice((statusAt + 2),)).trimEnd();
  /**
   The break between what Pi kept and the command's own words, which is nothing when Pi kept no text.
   */
  const breakBetween = (kept === '') ? '' : '\n\n';
  if (status === '') {
    return `${kept}${breakBetween}${block}\n`;
  }
  return `${kept}${breakBetween}${block}\n\n${status}`;
}

//endregion The file of one call's standard error

//region Arming

/**
 Arms the file at every `bash` call's standard error, for the whole session this extension is loaded in.

 Pi runs a `tool_call` handler with the arguments the tool is then run with, and a file it rewrites to is remembered by the call's own
 identifier; Pi runs a `tool_result` handler with that call's answer, even when the call was aborted, and that is where the words come
 back.

 @param pi - the extension API Pi hands its extensions

 @param folder - the folder a call's standard error file is made in

 @example
 ```ts
 armTheFileAtACommandsStandardError({ pi, folder: '/tmp', });
 ```
 */
export function armTheFileAtACommandsStandardError({
  pi,
  folder,
}: ArmingOfTheFileAtACommandsStandardError,): void {
  /**
   Function-scoped logger for this arming, which says once per session where a command's standard error goes.
   */
  const innerL = tagged({
    tag: armTheFileAtACommandsStandardError.name,
    l,
  },);
  innerL.debug(`every ${A_SHELL_COMMAND_TOOL} call's standard error goes to a file in ${folder}`,);
  /**
   The file each call's standard error goes to, by the call's own identifier.
   */
  const files = new Map<string, string>();
  pi.on(
    'tool_call',
    function giveTheCommandAFileForItsStandardError(event: ForeignBorrowed<ToolCallEvent>,) {
      if (event.toolName !== A_SHELL_COMMAND_TOOL) {
        return undefined;
      }
      /**
       The call's arguments as the record Pi hands a handler, which is the object the tool is then run with.
       */
      const input: Record<string, unknown> = event.input;
      /**
       The command this call asks Pi's `bash` tool to run, which Pi validated as a string before any handler saw it.
       */
      const { command, } = input;
      if ((typeof command) !== 'string') {
        return undefined;
      }
      /**
       The file this call's standard error goes to.
       */
      const file = fileOfOneCallsStandardError({
        folder,
        toolCallId: event.toolCallId,
      },);
      files.set(
        event.toolCallId,
        file,
      );
      input.command = commandWhoseStandardErrorIsAFile({
        command,
        file,
      },);
      return undefined;
    },
  );
  pi.on(
    'tool_result',
    async function putTheCommandsOwnWordsBack(event: ForeignBorrowed<ToolResultEvent>,) {
      /**
       The file this call's standard error went to, when this extension gave it one.
       */
      const file = files.get(event.toolCallId,);
      if (file === undefined) {
        return undefined;
      }
      files.delete(event.toolCallId,);
      /**
       What the command wrote there, which every ending of the call leaves behind for this hook to read.
       */
      const written = await wordsACommandWroteToItsStandardError({
        file,
      },);
      if ((!written.wrote) || (written.words === '')) {
        return undefined;
      }
      return {
        content: event.content
          .map(function withTheWords(part,) {
            return (part.type === 'text')
              ? {
                ...part,
                text: textWithTheCommandsOwnWords({
                  text: part.text,
                  words: written.words,
                },),
              }
              : part;
          },),
        ...(event.structuredContent === undefined ? {} : { structuredContent: event.structuredContent, }),
      };
    },
  );
}

//endregion Arming

//region The extension

/**
 The extension Pi loads for every run of the driver: it gives every shell command a file for its standard error and puts the words
 back into the call's result.

 @param pi - the extension API Pi hands its extensions

 @example
 ```ts
 // Pi loads this file with `--extension` and calls what it exports with itself.
 ```
 */
export default function aCommandsStandardErrorGoesToAFile(pi: ExtensionAPI,): void {
  armTheFileAtACommandsStandardError({
    pi,
    folder: env.TMPDIR ?? A_FOLDER_A_CALL_CAN_ALWAYS_WRITE,
  },);
}

//endregion The extension
