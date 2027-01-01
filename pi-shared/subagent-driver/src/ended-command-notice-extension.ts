/**
 The extension a run's Pi loads beside the masking and main-checkout guards: when the driver has ended a command for writing no byte
 past the idle limit, the result of that call is replaced by the sentence that says it was ended, how long it was silent for, and
 where long work belongs.

 The driver writes one line per ended command into the run's own folder before it ends the process
 (`src/ended-commands-file-of-a-run.ts`), and this extension reads the line of the call Pi is about to record as a result. A run that
 ended no command reads no line, and a Pi handed no file registers no handler at all.

 @module
 */

import type {
  ExtensionAPI,
  ToolResultEvent,
} from '@earendil-works/pi-coding-agent';
import type {
  ForeignBorrowed,
  ForeignHostCapability,
} from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';
import type { EndedCommand, } from './driver-types.ts';
import { durationTextOf, } from './duration-text-of.ts';
import {
  endedCommandOfCall,
  endedCommandsFileOfPiEnvironment,
} from './ended-commands-file-of-a-run.ts';
import { isRecord, } from './read-pi-fields.ts';

//region Constants

/**
 The name Pi's own tool carries a shell command, which is the one tool this extension rewrites the result of.
 */
const A_SHELL_COMMAND_TOOL = 'bash';

//endregion Constants

//region Types

/**
 What arming the notice needs.
 */
export type ArmingOfTheEndedCommandNotice = {
  /**
   The extension API Pi hands its extensions, which owns what a handler can do with it.
   */
  readonly pi: ForeignHostCapability<ExtensionAPI>;

  /**
   The file the driver appends its lines about ended commands to.
   */
  readonly file: string;
};

/**
 What the replacement result holds: one text block, and whether the call failed.
 */
export type EndedCommandResult = {
  /**
   The sentence, and what the command printed before it went quiet.
   */
  readonly content: {
    readonly type: 'text';
    readonly text: string;
  }[];

  /**
   Whether the call failed, which it did because the driver ended it.
   */
  readonly isError: true;
};

//endregion Types

//region The sentence and the result

/**
 Builds the sentence the agent reads as the result of a command the driver ended: that it was ended, after how long it wrote no byte,
 and where long work belongs.

 @param ended - what the driver measured and names

 @returns the sentence, without the command's own output

 @example
 ```ts
 const sentence = sentenceOfEndedCommand({ ended, });
 ```
 */
export function sentenceOfEndedCommand({ ended, }: { readonly ended: EndedCommand },): string {
  return `The driver ended this command after ${durationTextOf(ended.idleMilliseconds,)} with no byte written by it or anything it started (the ${ended.tool} call had been open ${durationTextOf(ended.openMilliseconds,)}; the idle limit is ${durationTextOf(ended.limitMilliseconds,)}). Long work belongs in a unit of its own, such as \`systemd-run --user --slice=agent-work.slice --unit=<name> --wait <command>\`, so a silent build or wait does not hold the agent's place.`;
}

/**
 Reads the text a result held before the driver ended the command, so the output it printed before going quiet is not lost.

 @param content - the content blocks Pi passes the handler, of any shape

 @returns the text blocks joined, or empty text when there were none
 */
function textInContent(content: unknown,): string {
  if (!Array.isArray(content,)) {
    return '';
  }
  /**
   The text each block holds, in the order the blocks came.
   */
  const texts: string[] = [];
  for (const block of content) {
    if (!isRecord(block,)) {
      continue;
    }
    /**
     The two fields a text block carries, read after the shape check.
     */
    const {
      type,
      text,
    } = block;
    if ((type === 'text') && ((typeof text) === 'string')) {
      texts.push(text,);
    }
  }
  return texts.join('\n',)
    .trim();
}

/**
 Builds the result that replaces the result of a call the driver ended.

 @param ended - what the driver measured and names

 @param content - what the call answered before the result is replaced

 @returns the replacement result, marked as an error so the agent treats the command as not finished

 @example
 ```ts
 const result = resultOfEndedCommand({ ended, content: [], });
 ```
 */
export function resultOfEndedCommand({
  ended,
  content,
}: {
  readonly ended: EndedCommand;
  readonly content: unknown;
},): EndedCommandResult {
  /**
   What the command printed before the driver ended it.
   */
  const output = textInContent(content,);
  /**
   The sentence that says what happened to the call.
   */
  const sentence = sentenceOfEndedCommand({ ended, },);
  return {
    content: [{
      type: 'text',
      text: (output === '') ? sentence : `${sentence}\n\nThe command had printed:\n${output}`,
    },],
    isError: true,
  };
}

//endregion The sentence and the result

//region The extension

/**
 Arms the notice in one Pi: a `tool_result` handler that replaces the result of a shell call the driver ended.

 @param pi - the extension API Pi hands its extensions

 @param file - the file the driver appends its lines about ended commands to

 @example
 ```ts
 armTheEndedCommandNotice({ pi, file: '/runs/a-1/ended-commands.jsonl' });
 ```
 */
export function armTheEndedCommandNotice({
  pi,
  file,
}: ArmingOfTheEndedCommandNotice,): void {
  pi.on(
    'tool_result',
    async function replaceTheResultOfAnEndedCommand(event: ForeignBorrowed<ToolResultEvent>,) {
      if (event.toolName !== A_SHELL_COMMAND_TOOL) {
        return undefined;
      }
      /**
       The ended command the driver wrote for this call, when it wrote one.
       */
      const { ended, } = await endedCommandOfCall({
        file,
        toolCallId: event.toolCallId,
      },);
      if (ended === undefined) {
        return undefined;
      }
      return resultOfEndedCommand({
        ended,
        content: event.content,
      },);
    },
  );
}

/**
 The extension Pi loads for a run: it reads the file the driver wrote in its environment and arms the notice for it.

 @param pi - the extension API Pi hands its extensions

 @example
 ```ts
 // Pi loads this file with `--extension` and calls what it exports with itself.
 ```
 */
export default function endedCommandNotice(pi: ExtensionAPI,): void {
  /**
   The file the driver named in Pi's environment, when it named one.
   */
  const { file, } = endedCommandsFileOfPiEnvironment({ environment: process.env, },);
  if (file === undefined) {
    return;
  }
  armTheEndedCommandNotice({
    pi,
    file,
  },);
}

//endregion The extension
