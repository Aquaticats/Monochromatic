/**
 Normalize the nullable Codex Stop inputs before any file access or wording checks.
 The executable and decision logic are shared between both hosts.

 @module
 */

import type { TaskListState, } from './continuation-tasks.ts';
import type { StopInput, } from '@monochromatic-dev/claude-code-plugin-hook-type/ts';
import { makeHookInputParser, } from '../../runtime/handler-runtime.ts';

//region Stop payload

/**
 Codex 0.177.4 sends a turn ID on Stop. Claude Code 2.1.346 sends a prompt ID instead.
 */
export type StopEvent = StopInput & { readonly turn_id?: string; };

/**
 Only the transcript path and final reply can be null on the Codex wire.
 */
type WireEvent = Omit<StopEvent, 'transcript_path' | 'last_assistant_message'> & {
  readonly transcript_path: unknown;
  readonly last_assistant_message?: unknown;
};

/**
 Parse the trusted host envelope before narrowing the nullable fields.
 */
const parseWireEvent = makeHookInputParser<WireEvent>();

/**
 Missing replies and transcript paths become empty strings, never a path named null.

 @param raw - Stop hook stdin

 @returns event with usable strings at nullable fields

 @example
 ```ts
 const event = stopRemindersParser(raw);
 ```
 */
export function stopRemindersParser(raw: string,): StopEvent {
  /**
   The host supplies the remaining fields in the same shape.
   */
  const {
    transcript_path,
    last_assistant_message,
    ...event
  } = parseWireEvent(raw,);
  return {
    ...event,
    transcript_path: (typeof transcript_path) === 'string' ? transcript_path : '',
    last_assistant_message: (typeof last_assistant_message) === 'string' ? last_assistant_message : '',
  };
}

/**
 Host-independent evidence for a single attempt to end the current turn.
 */
export type TurnFacts = {
  readonly plan: boolean;
  readonly unavailable: boolean;
  readonly retryEvidence: boolean;
  readonly worked: boolean;
  readonly depth: number;
  readonly previousReminders: readonly string[];
  readonly tasks: TaskListState;
  readonly questionOpen: boolean;
  readonly questionClosedUnanswered: boolean;
};

//endregion Stop payload

//region Question routing

/**
 The host chooses the question instructions and identifies verdicts from different clients.
 */
export type StopHost = 'Claude Code' | 'Codex';

/**
 The question tool can vary by client, mode and model catalog.
 */
export const CODEX_QUESTION = [
  'Use `request_user_input_async` if available. Leave the question open and continue independent work.',
  'If only the synchronous `request_user_input` tool is available, ask with that tool.',
  'If neither is available, ask once in plain text. Do not repeat an unanswered question.',
] as const;

//endregion Question routing
