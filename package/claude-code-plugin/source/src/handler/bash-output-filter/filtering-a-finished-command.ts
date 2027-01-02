/**
 Filters the output of a shell command after it ran.

 The command itself is never changed for this: Claude Code runs it as written, hands its result to the
 `PostToolUse` hook, and shows the model what the hook answers.

 A command that fails sends `PostToolUseFailure`, whose output no hook can replace
 (measured on Claude Code 2.1.358), so the model reads a failure as the command printed it.

 @module
 */

import type {
  BashToolInput,
  PostToolUseInput,
  PostToolUseOutput,
} from '@monochromatic-dev/claude-code-plugin-hook-type/ts';
import type { ReadonlyDeep, } from 'type-fest';

import {
  filterOutput,
  loggerForFilter,
} from './filter-line-pipeline.ts';
import { pathCollapseContextOf, } from './filter-patterns.ts';
import {
  isAllowed,
  shouldSkip,
} from './validation.ts';

//region Reading the result

/**
 Result of a `Bash` call whose output can be filtered.
 */
type FilterableResult = Readonly<Record<string, unknown>> & {
  readonly stdout: string;
};

/**
 Whether the result holds the whole output as text.

 A long output stands in a file, and the result holds only its start and the path of that file.
 It is left alone, so that the start and the file say the same.

 @param result - `tool_response` of a `Bash` call

 @returns whether `stdout` is text that stands nowhere else

 @example
 ```ts
 isFilterableResult({ stdout: 'a', stderr: '', interrupted: false, isImage: false, });
 ```
 */
function isFilterableResult(result: unknown,): result is FilterableResult {
  return ((typeof result) === 'object')
    && (result !== null)
    && ('stdout' in result)
    && ((typeof result.stdout) === 'string')
    && (!('persistedOutputPath' in result))
    && (!(('isImage' in result) && (result.isImage === true)));
}

/**
 Whether a tool input is the one of `Bash`.

 @param input - tool input to check

 @returns whether it has a `command` text

 @example
 ```ts
 isBashToolInput({ command: 'ls', });
 ```
 */
function isBashToolInput(input: Readonly<Record<string, unknown>>,): input is BashToolInput {
  return (typeof input.command) === 'string';
}

//endregion Reading the result

//region Answer

/**
 Answers a finished tool call with its filtered output.

 @param event - `PostToolUse` event of Claude Code

 @returns the result with filtered output, or nothing when the output stays as it is

 @example
 ```ts
 answerToAFinishedCommand(event);
 ```
 */
async function answerToAFinishedCommand(event: ReadonlyDeep<PostToolUseInput>,): Promise<PostToolUseOutput> {
  if ((event.tool_name !== 'Bash') || (!isBashToolInput(event.tool_input,)))
    return {};
  /**
   Result Claude Code would show.
   */
  const result: unknown = event.tool_response;
  /**
   Command as it ran.
   */
  const { command, } = event.tool_input;
  if ((!isFilterableResult(result,))
    || (!isAllowed(command,))
    || shouldSkip(command,))
    return {};
  try {
    /**
     Prefixes of this call's own folder and home, read per event so a standing service answers another session's folder too.
     */
    const pathContext = await pathCollapseContextOf({
      cwd: event.cwd,
      ...(process.env
        .HOME
        === undefined ? {} : { home: process.env
          .HOME, }),
    },);
    /**
     Output without what wastes tokens.
     */
    const stdout = filterOutput({
      input: result.stdout,
      context: pathContext,
    },);
    return (stdout === result.stdout)
      ? {}
      : {
        hookSpecificOutput: {
          hookEventName: 'PostToolUse',
          updatedToolOutput: {
            ...result,
            stdout,
          },
        },
      };
  }
  catch (error: unknown) {
    // Losing the output of a command is worse than showing it unfiltered.
    loggerForFilter.warn(`filtering failed, the output stays as it is: ${String(error,)}`,);
    return {};
  }
}

//endregion Answer

export {
  answerToAFinishedCommand,
  isBashToolInput,
};
