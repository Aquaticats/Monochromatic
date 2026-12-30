#!/usr/bin/env node
/**
 The Claude Code advisor MCP server and the pieces it joins: the reviewer
 process boundary, settings reader, call ledger, calling-conversation finder
 and serialized conversation writer.

 When launched as the `advisor-mcp` bin the module serves MCP over stdio with
 one `advisor` tool; when imported for its exports it serves nothing.

 @module
 */

import { realpath, } from 'node:fs/promises';
import { resolve, } from 'node:path';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import {
  createDiagnosticLogger,
  serve,
  type McpServerHandle,
} from '@monochromatic-dev/mcp-stdio/ts';

import { createAdvisorServer, } from './advisor-server.ts';

//region Constants

/**
 Wall time of the longest advisor call measured on a recorded long session.

 A Fable reviewer at effort `xhigh` read a conversation of 1,178 messages that
 was refused once for size and cut to about 898,000 tokens, and answered after
 332.4 s in all, on 2026-12-20
 (`doc/handover/claude-code-mcp-advisor-grilling-evidence/measurements-of-the-reviewer-on-recorded-long-sessions.md`).
 The other measured Fable reads at `xhigh` took 176.5 s, 199.6 s and 322.2 s.
 */
const LONGEST_MEASURED_ADVISOR_CALL_MS = 332_400;

/**
 How many times the longest measured call the deadline allows.

 A review's time follows how long the reviewer thinks, not how much it reads:
 across the measured reads the time varied almost twofold with no order by input
 size. Twice the longest call leaves room for a review that thinks that much
 longer than the longest one seen.
 */
const ADVISOR_CALL_DEADLINE_MARGIN = 2;

/**
 Deadline in milliseconds one advisor call shares across every reviewer model
 attempt and size retry.
 */
const ADVISOR_CALL_DEADLINE_MS = LONGEST_MEASURED_ADVISOR_CALL_MS * ADVISOR_CALL_DEADLINE_MARGIN;

/**
 Reviewer effort level passed as `--effort` to every reviewer attempt.

 On the one conversation read at both levels, `high` took 108.5 s with 7,975
 thinking tokens and `xhigh` 199.6 s with 16,966; both reviews named the same
 two leading problems and the `xhigh` review named three more specific ones.
 The spread between repeated runs is not measured, because the plan's Fable
 limit refused the repeats, so the comparison decides nothing and this stays at
 `xhigh`, the highest level below `max`, as the Pi advisor uses
 (`doc/handover/claude-code-mcp-advisor-grilling-evidence/measurements-of-the-reviewer-on-recorded-long-sessions.md`).
 */
const ADVISOR_REVIEWER_EFFORT = 'xhigh';

//endregion Constants

//region Logger

/**
 Logger root for the advisor MCP entry point.
 */
const advisorMcpLogger = createDiagnosticLogger({ tag: 'advisor-mcp', },);

/**
 Module logger.
 */
const l = tagged({
  tag: 'index',
  l: advisorMcpLogger,
},);

//endregion Logger

//region Public re-exports

export { settingsLogger, } from './advisor-settings-constants.ts';
export {
  AdvisorLedgerError,
  appendAdvisorLedgerEntry,
  readAdvisorLedger,
} from './advisor-call-ledger.ts';
export type {
  AdvisorLedgerEntry,
  AdvisorLedgerEntryInput,
  AdvisorLedgerRead,
  AppendAdvisorLedgerEntryOptions,
} from './advisor-call-ledger.ts';
export { createAdvisorServer, } from './advisor-server.ts';
export type { CreateAdvisorServerOptions, } from './advisor-server.ts';
export {
  ADVISOR_QUESTION_DESCRIPTION,
  ADVISOR_SERVER_INSTRUCTIONS,
  ADVISOR_SERVER_NAME,
  ADVISOR_SERVER_TITLE,
  ADVISOR_TOOL_DESCRIPTION,
  ADVISOR_TOOL_META,
  ADVISOR_TOOL_NAME,
} from './advisor-server-text.ts';
export type { AdvisorCallOutcome, } from './advisor-call-types.ts';
export {
  AdvisorSettingsError,
  DEFAULT_ADVISOR_SETTINGS,
  parseAdvisorSettings,
  readAdvisorSettings,
} from './advisor-settings.ts';
export type { AdvisorSettings, } from './advisor-settings.ts';
export {
  advisorLedgerFilePath,
  advisorSettingsFilePath,
} from './advisor-user-paths.ts';
export type { AdvisorUserPathOptions, } from './advisor-user-paths.ts';
export {
  ADVISOR_REVIEWER_MARKER_VALUE,
  ADVISOR_REVIEWER_MARKER_VARIABLE,
  REVIEWER_DISABLE_ADVISOR_VALUE,
  REVIEWER_DISABLE_ADVISOR_VARIABLE,
  reviewerArguments,
  reviewerEnvironment,
} from './reviewer-environment.ts';
export { AdvisorReviewerError, } from './reviewer-error.ts';
export { runReviewer, } from './reviewer-run.ts';
export {
  CALLING_CONVERSATION_POLL_INTERVAL_MS,
  CALLING_CONVERSATION_RECENT_FILE_WINDOW_MS,
  CALLING_CONVERSATION_TAIL_SEARCH_LIMIT_BYTES,
  CALLING_CONVERSATION_TAIL_WINDOW_BYTES,
  CALLING_CONVERSATION_WAIT_LIMIT_MS,
  CallingConversationFinderError,
  findCallingConversation,
  type CallingConversationFinderErrorKind,
  type CallingConversationFoundBy,
  type CallingConversationFoundIn,
  type CallingConversationKind,
  type FindCallingConversationOptions,
  type FoundCallingConversation,
} from './find-calling-conversation.ts';
export type {
  AdvisorReviewerErrorKind,
  ReviewerAnswered,
  ReviewerAttempt,
  ReviewerAttemptOutcome,
  ReviewerFallback,
  ReviewerInputTooLarge,
  ReviewerRunOptions,
  ReviewerRunResult,
  ReviewerUsage,
} from './reviewer-types.ts';
export { serializeConversation, } from './serialized-conversation.ts';
export { joinSerializedConversation, } from './serialized-conversation-join.ts';
export { AdvisorSerializedConversationError, } from './serialized-conversation-error.ts';
export type {
  AdvisorSerializedConversationErrorKind,
} from './serialized-conversation-error.ts';
export type {
  JoinSerializedConversationOptions,
  SerializeConversationOptions,
  SerializedConversation,
  SerializedConversationItem,
} from './serialized-conversation-types.ts';

//endregion Public re-exports

//region Helpers

/**
 Report whether this module is the launched executable.

 @returns true when the process was started as the built bin

 @example
 ```ts
 await isDirectlyExecuted();
 ```
 */
async function isDirectlyExecuted(): Promise<boolean> {
  /**
   Path the process was launched through, when launched at all.
   */
  const [, launchedPath,] = process.argv;
  if (launchedPath === undefined)
    return false;
  /**
   Real path of this module in the built output.
   */
  const modulePath = await realpath(import.meta.filename,);
  try {
    /**
     Real path the process was launched through.
     */
    const launched = await realpath(launchedPath,);
    /**
     Built launcher a shim an older install wrote, which imports this source beside the build.
     */
    const launcherPath = resolve(
      import.meta.dirname,
      '../dist/final/node/index.mjs',
    );
    return (launched === modulePath) || (launched === await realpath(launcherPath,));
  }
  catch (error: unknown) {
    l.debug(`could not resolve launch path ${launchedPath}: ${String(error,)}`,);
    return false;
  }
}

//endregion Helpers

//region Bin entry: runs only when executed directly

/**
 Whether this module was launched as the executable rather than imported for its exports.

 Compares real paths because bin shims reach the built file through symlinks.
 */
const isBinLaunch = await isDirectlyExecuted();

if (isBinLaunch) {
  /**
   Server handle serving the one advisor tool over stdio.
   */
  const server: McpServerHandle = createAdvisorServer({
    deadlineMs: ADVISOR_CALL_DEADLINE_MS,
    effort: ADVISOR_REVIEWER_EFFORT,
  },);
  await serve({ server, },);
  l.debug('advisor-mcp server exited',);
}

//endregion Bin entry
