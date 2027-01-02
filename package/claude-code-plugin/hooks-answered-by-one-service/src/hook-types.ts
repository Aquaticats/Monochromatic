/**
 Endpoint definitions the service can run in a worker thread, with the type parameters erased at the thread boundary.
 
 @module
 */

import {
  BASH_OUTPUT_FILTER_HOOK,
  GUARDRAIL_HOOK,
} from '@monochromatic-dev/claude-code-plugin-source/runtime/hook-entries';
import type {
  HookPluginDefinition,
  WriterOutput,
} from '@monochromatic-dev/claude-code-plugin-source/runtime';

/**
 One hook entry with its input and output types erased, as messages between the server and a worker carry it.
 */
export type ErasedHookDefinition = Readonly<{
  readonly name: string;
  readonly deadlineMs?: number;
  readonly deadlineAnswer?: (deadline: {
    readonly hookName: string;
    readonly deadlineMs: number;
  },) => unknown;
  readonly parser: (raw: string,) => unknown;
  readonly handler: (event: unknown,) => unknown;
  readonly writer: (output: unknown,) => WriterOutput;
}>;

/**
 Erases one typed hook definition's input and output types for the worker boundary.
 
 The parser and handler in one definition agree on the input type, and the handler and writer agree on the output type,
 so the assertions only remove what TypeScript can no longer see after the definition crosses a thread message.
 
 @param definition - typed hook entry
 
 @returns the same entry with unknown input and output
 
 @example
 ```ts
 const erased = eraseHookDefinition(GUARDRAIL_HOOK);
 ```
 */
export function eraseHookDefinition<TInput, TOutput,>(
  definition: HookPluginDefinition<TInput, TOutput>,
): ErasedHookDefinition {
  return {
    name: definition.name,
    ...(definition.deadlineMs === undefined ? {} : { deadlineMs: definition.deadlineMs, }),
    ...(definition.deadlineAnswer === undefined
      ? {}
      : {
        deadlineAnswer: function deadlineAnswerOf(deadline: {
          readonly hookName: string;
          readonly deadlineMs: number;
        },): unknown {
          return definition.deadlineAnswer?.(deadline,);
        },
      }),
    parser: function parse(raw: string,): unknown {
      return definition.parser(raw,);
    },
    handler: function judge(event: unknown,): unknown {
      // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- the parser of this same definition produced the event, and its type is erased only at the worker boundary
      return definition.handler(event as TInput,);
    },
    writer: function write(output: unknown,): WriterOutput {
      // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- the handler of this same definition produced the output, and its type is erased only at the worker boundary
      return definition.writer(output as TOutput,);
    },
  };
}

/**
 The two built-in endpoints this service answers.
 
 @returns endpoint path to its erased hook definition
 
 @example
 ```ts
 const hooks = builtInHookDefinitions();
 ```
 */
export function builtInHookDefinitions(): ReadonlyMap<string, ErasedHookDefinition> {
  return new Map<string, ErasedHookDefinition>([
    [
      '/guardrail',
      eraseHookDefinition(GUARDRAIL_HOOK,),
    ],
    [
      '/bash-output-filter',
      eraseHookDefinition(BASH_OUTPUT_FILTER_HOOK,),
    ],
  ],);
}

/**
 The error's name alone, safe to log without the command or file text an error message may carry.
 
 @param error - caught value
 
 @returns its name, or the value's own type name
 
 @example
 ```ts
 errorNameOf(new SyntaxError('{"command":"secret"}')); // 'SyntaxError'
 ```
 */
export function errorNameOf(error: unknown,): string {
  if (Error.isError(error,))
    return error.name;
  return typeof error;
}
