/**
 The public entry of one advisor MCP tool call: execute it and append its
 single call-ledger line however it ended.

 @module
 */

import { performance, } from 'node:perf_hooks';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import type { ToolCallResult, } from '@monochromatic-dev/mcp-stdio/ts';

import { executeAdvisorCall, } from './advisor-call-execute.ts';
import type { RunAdvisorCallOptions, } from './advisor-call-types.ts';
import {
  nonBlankText,
  userPathOptionsOf,
  NOT_A_NON_BLANK_STRING,
} from './advisor-call-values.ts';
import {
  appendAdvisorLedgerEntry,
  type AdvisorLedgerEntryInput,
} from './advisor-call-ledger.ts';
import { tokensUsedByAttempts, } from './advisor-ledger-record.ts';
import { diagnosticLogger, } from './diagnostic-logger.ts';

//region Constants

/**
 Ledger identifier written when a call arrived without the session or tool-call
 id the ledger schema requires.
 */
const UNKNOWN_LEDGER_IDENTIFIER = '(unknown)' as const;

/**
 Milliseconds in one second, used for the ledger's wall-clock seconds.
 */
const MS_PER_SECOND = 1_000;

//endregion Constants

//region Public API

/**
 Run one advisor tool call and append its single call-ledger line.

 @param options - call inputs from the MCP handler

 @returns MCP tool result carrying the advice or a plain refusal

 @example
 ```ts
 await runAdvisorCall(options);
 ```
 */
export async function runAdvisorCall(
  options: RunAdvisorCallOptions,
): Promise<ToolCallResult> {
  /**
   Logger tagged for the call boundary.
   */
  const l = tagged({
    tag: runAdvisorCall.name,
    l: diagnosticLogger,
  },);
  /**
   Wall-clock start used for the ledger's seconds field.
   */
  const startedAtMs = performance.now();
  /**
   Finished call outcome, text and ledger facts.
   */
  const record = await executeAdvisorCall(options,);
  /**
   Wall-clock seconds the call took.
   */
  const seconds = (performance.now() - startedAtMs) / MS_PER_SECOND;
  /**
   Server environment holding Claude Code's session variables.
   */
  const { environment, } = options;
  /**
   Raw session id value from the server environment.
   */
  const rawSessionId = environment.CLAUDE_CODE_SESSION_ID;
  /**
   Session id read from the server environment, or the absent sentinel.
   */
  const sessionId = nonBlankText(rawSessionId,);
  /**
   Raw tool-call id value from request metadata.
   */
  const rawToolCallId = options.requestMeta?.['claudecode/toolUseId'];
  /**
   Tool-call id read from request metadata, or the absent sentinel.
   */
  const toolCallId = nonBlankText(rawToolCallId,);
  /**
   Ledger entry for this call.
   */
  const entry: AdvisorLedgerEntryInput = {
    sessionId: sessionId === NOT_A_NON_BLANK_STRING ? UNKNOWN_LEDGER_IDENTIFIER : sessionId,
    toolCallId: toolCallId === NOT_A_NON_BLANK_STRING ? UNKNOWN_LEDGER_IDENTIFIER : toolCallId,
    ...(record.model === undefined ? {} : { model: record.model, }),
    ...(record.fallbackReason === undefined ? {} : { fallbackReason: record.fallbackReason, }),
    serializedTextBytes: record.serializedTextBytes,
    tokens: tokensUsedByAttempts(record.attempts,),
    seconds,
    outcome: record.outcome,
  };
  try {
    await appendAdvisorLedgerEntry({
      ...userPathOptionsOf({
        ...(options.home === undefined ? {} : { home: options.home, }),
        environment: options.environment,
      },),
      entry,
    },);
  }
  catch (error: unknown) {
    l.warn(`could not append call ledger line: ${caughtValueText(error,)}`,);
  }
  return {
    content: [{
      type: 'text',
      text: record.text,
    },],
    ...(record.isError ? { isError: true, } : {}),
  };
}

//endregion Public API
