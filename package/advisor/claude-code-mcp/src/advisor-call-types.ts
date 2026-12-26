/**
 Internal outcome shapes of one advisor MCP tool call.

 @module
 */

import type {
  RequestMeta,
  ToolCallResult,
} from '@monochromatic-dev/mcp-stdio/ts';

import type { ReviewerAttempt, } from './reviewer-types.ts';

//region Types

/**
 How one advisor tool call ended, written to the call ledger.

 The values name the refusal branches and reviewer endings plainly so a
 ledger reader can tell them apart without the conversation or advice.
 */
export type AdvisorCallOutcome =
  | 'answered'
    | 'disabled'
    | 'settings-invalid'
    | 'recursion-refused'
    | 'missing-call-metadata'
    | 'conversation-not-found'
    | 'input-too-large'
    | 'reviewer-exhausted'
    | 'reviewer-deadline'
    | 'cancelled'
    | 'error';

/**
 One completed call's outcome, text the calling model sees, and ledger facts.

 A call that refused still carries an outcome and zero or more attempts, so the
 ledger records every call however it ended.
 */
export type AdvisorCallRecord = Readonly<{
  /**
   How the call ended.
   */
  readonly outcome: AdvisorCallOutcome;
  /**
   Text returned to the calling model, plain prose naming what happened and
   what to fix for a refusal.
   */
  readonly text: string;
  /**
   Whether the text reports a refusal or failure.
   */
  readonly isError: boolean;
  /**
   Model name the reviewer run reported for the answering model, when one answered.
   */
  readonly model?: string;
  /**
   Why earlier models did not answer, when any failed.
   */
  readonly fallbackReason?: string;
  /**
   UTF-8 bytes of the full serialized conversation before any size cut, zero
   when the call refused before a conversation was serialized.
   */
  readonly serializedTextBytes: number;
  /**
   Every reviewer attempt made during the call, in order.
   */
  readonly attempts: readonly ReviewerAttempt[];
}>;


/**
 Inputs of one advisor tool call from the MCP handler.
 */
export type RunAdvisorCallOptions = Readonly<{
  /**
   Optional focus question passed by the calling model.
   */
  readonly question?: string;
  /**
   Request `_meta`, carrying `claudecode/toolUseId`.
   */
  readonly requestMeta?: RequestMeta;
  /**
   Cancellation signal of this running call.
   */
  readonly signal: AbortSignal;
  /**
   Server environment holding Claude Code's session variables.
   */
  readonly environment: NodeJS.ProcessEnv;
  /**
   Disposable home folder override for tests; defaults to the runtime home.
   */
  readonly home?: string;
  /**
   Server working folder, used when `CLAUDE_PROJECT_DIR` is absent.
   */
  readonly cwd: string;
  /**
   Deadline in milliseconds shared by every reviewer attempt and size retry.
   */
  readonly deadlineMs: number;
  /**
   Optional reviewer effort level passed as `--effort` to every attempt,
   omitted when absent.
   */
  readonly effort?: string;
  /**
   Optional reviewer executable override; defaults to `claude` on `PATH`.
   */
  readonly executable?: string;
  /**
   Wall-clock milliseconds when the MCP server started, used to set aside scripts
   started before it when a newer running script remains.
   */
  readonly serverStartedAtMs?: number;
}>;

//endregion Types
