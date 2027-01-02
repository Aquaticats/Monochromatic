/**
 Lightweight metadata for each built-in hook endpoint: name, bound, deadline answer, writer and settings header names.

 Kept apart from the handlers so the service's main thread does not load parser and judge code that only a worker uses.

 @module
 */

import type {
  PostToolUseOutput,
  PreToolUseOutput,
  SessionStartOutput,
} from '@monochromatic-dev/claude-code-plugin-hook-type/ts';

import {
  makeJsonWriter,
  type WriterOutput,
} from '../runtime/handler-runtime.ts';
import {
  BLOCKING_TIMEOUT_ENABLED_ENV,
  DISABLE_BACKGROUND_TASKS_ENV,
} from '../handler/bash-output-filter/blocking-timeout.ts';

/**
 Metadata one hook endpoint exposes without loading its parser or judge.
 */
type HookEntryMetadata<TOutput> = Readonly<{
  readonly name: string;
  readonly deadlineMs?: number;
  readonly deadlineAnswer?: (deadline: {
    readonly hookName: string;
    readonly deadlineMs: number;
  },) => TOutput;
  readonly writer: (output: TOutput,) => WriterOutput;
}>;

/**
 Erased endpoint metadata the service's main thread reads.
 */
type ErasedHookEntryMetadata = Readonly<{
  readonly name: string;
  readonly deadlineMs?: number;
  readonly deadlineAnswer?: (deadline: {
    readonly hookName: string;
    readonly deadlineMs: number;
  },) => unknown;
  readonly writer: (output: unknown,) => WriterOutput;
}>;

/**
 One environment variable the Bash output filter takes from an HTTP request header.
 */
type HookSettingsHeader = Readonly<{
  readonly envName: string;
  readonly headerName: string;
}>;

/**
 Header names Claude Code fills from the session variables the filter reads.
 */
const BASH_OUTPUT_FILTER_SETTINGS_HEADERS: readonly HookSettingsHeader[] = [
  {
    envName: BLOCKING_TIMEOUT_ENABLED_ENV,
    headerName: 'x-monochromatic-bash-blocking-timeout-enabled',
  },
  {
    envName: DISABLE_BACKGROUND_TASKS_ENV,
    headerName: 'x-claude-code-disable-background-tasks',
  },
];

/**
 The guardrail entry's metadata.
 */
const GUARDRAIL_ENTRY_METADATA: HookEntryMetadata<PreToolUseOutput> = {
  name: 'guardrail',
  deadlineAnswer: function guardrailDeadlineAnswer({ deadlineMs, },): PreToolUseOutput {
    return {
      hookSpecificOutput: {
        hookEventName: 'PreToolUse',
        permissionDecision: 'deny',
        permissionDecisionReason: `guardrail met its ${String(deadlineMs,)} ms bound before it finished judging this call, so the call was refused and did not run. Run the call again.`,
      },
    };
  },
  writer: makeJsonWriter<PreToolUseOutput>(),
};

/**
 The Bash output filter entry's metadata.
 */
const BASH_OUTPUT_FILTER_ENTRY_METADATA: HookEntryMetadata<SessionStartOutput | PreToolUseOutput | PostToolUseOutput> = {
  name: 'bash-output-filter',
  writer: makeJsonWriter<SessionStartOutput | PreToolUseOutput | PostToolUseOutput>(),
};

/**
 Erases one metadata entry's output type for the service's main thread.
 
 @param metadata - typed metadata entry
 
 @returns the same metadata with unknown output
 
 @example
 ```ts
 eraseHookEntryMetadata(GUARDRAIL_ENTRY_METADATA);
 ```
 */
function eraseHookEntryMetadata<TOutput>(
  metadata: HookEntryMetadata<TOutput>,
): ErasedHookEntryMetadata {
  return {
    name: metadata.name,
    ...(metadata.deadlineMs === undefined ? {} : { deadlineMs: metadata.deadlineMs, }),
    ...(metadata.deadlineAnswer === undefined
      ? {}
      : {
        deadlineAnswer: function deadlineAnswerOf(deadline: {
          readonly hookName: string;
          readonly deadlineMs: number;
        },): unknown {
          return metadata.deadlineAnswer?.(deadline,);
        },
      }),
    writer: function write(output: unknown,): WriterOutput {
      // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- this writer belongs to the same metadata whose output type was erased
      return metadata.writer(output as TOutput,);
    },
  };
}

/**
 The built-in endpoint metadata the service's main thread needs.
 
 @returns endpoint path to erased metadata
 
 @example
 ```ts
 builtInHookMetadata();
 ```
 */
function builtInHookMetadata(): ReadonlyMap<string, ErasedHookEntryMetadata> {
  return new Map<string, ErasedHookEntryMetadata>([
    [
      '/guardrail',
      eraseHookEntryMetadata(GUARDRAIL_ENTRY_METADATA,),
    ],
    [
      '/bash-output-filter',
      eraseHookEntryMetadata(BASH_OUTPUT_FILTER_ENTRY_METADATA,),
    ],
  ],);
}

export type {
  ErasedHookEntryMetadata,
  HookEntryMetadata,
  HookSettingsHeader,
};

export {
  BASH_OUTPUT_FILTER_ENTRY_METADATA,
  BASH_OUTPUT_FILTER_SETTINGS_HEADERS,
  builtInHookMetadata,
  GUARDRAIL_ENTRY_METADATA,
};
