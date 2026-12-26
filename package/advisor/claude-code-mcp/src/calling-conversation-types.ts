/**
 Shared types for finding the Claude Code session file and end record of the
 conversation that made one MCP tool call.

 @module
 */

import type { AssistantRecord, } from '@monochromatic-dev/claude-code-plugin-session-transcript/ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';

//region Kinds

/**
 How the finder matched the call to its end record.

 `call-record` means a complete assistant record holds the request's own
 tool-call identifier. `newest-started-call` means the request came from a
 script and the finder used the newest `call-started` record instead.
 */
type CallingConversationFoundBy =
  | 'call-record'
    | 'newest-started-call'
    | 'running-script';

/**
 Which session root file the finder selected in the project folder.

 `environment-named-file` is the file named by `CLAUDE_CODE_SESSION_ID`.
 `environment-naming-file` is another file whose records name that id as
 `session_id`. For a subagent call the returned transcript sits in the chosen
 root session's `subagents` folder.
 */
type CallingConversationFoundIn =
  | 'environment-named-file'
    | 'environment-naming-file';

/**
 Which conversation the finder read.
 */
type CallingConversationKind =
  | 'main-conversation'
    | 'subagent-conversation';

/**
 Every distinct way the calling-conversation finder refuses to answer.
 */
type CallingConversationFinderErrorKind =
  | 'invalid-input'
    | 'session-folder-not-found'
    | 'session-folder-unreadable'
    | 'session-file-not-found'
    | 'session-file-search-bound-reached'
    | 'call-record-not-found'
    | 'started-call-not-found'
    | 'started-call-record-not-found'
    | 'script-call-ambiguous'
    | 'script-call-record-not-found';

//endregion Kinds

//region Results

/**
 Where the calling conversation lives and how the finder traced it.
 */
type FoundCallingConversation = Readonly<{
  /**
   Absolute path of the session or subagent JSONL file holding the call.
   */
  readonly transcriptPath: string;
  /**
   Complete assistant record the conversation ends at.
   */
  readonly endRecord: AssistantRecord;
  /**
   Uuid of {@link endRecord} when that record carries a non-empty string uuid.
   */
  readonly endRecordUuid?: string;
  /**
   How the call was matched to {@link endRecord}.
   */
  readonly foundBy: CallingConversationFoundBy;
  /**
   Which root session file in the project folder was selected.
   */
  readonly foundIn: CallingConversationFoundIn;
  /**
   Whether the transcript is the main conversation or a subagent conversation.
   */
  readonly conversationKind: CallingConversationKind;
  /**
   Description its sibling `.meta.json` records for a subagent conversation, when present.
   */
  readonly conversationDescription?: string;
}>;

/**
 Inputs the finder takes from what an MCP server knows when its tool is called.
 */
type FindCallingConversationOptions = Readonly<{
  /**
   Value of `CLAUDE_CODE_SESSION_ID`, naming the calling Claude Code process.
   */
  readonly sessionId: string;
  /**
   Caller's project folder, from `CLAUDE_PROJECT_DIR` or the server's working folder.
   */
  readonly projectFolder: string;
  /**
   Value of `_meta['claudecode/toolUseId']` from the `tools/call` request.
   */
  readonly toolUseId: string;
  /**
   Optional focus question from the tool arguments, used to tell running scripts apart.
   */
  readonly question?: string;
  /**
   Wall-clock milliseconds when the MCP server started; scripts whose REPL message
   predates this are set aside when a newer running script remains.
   */
  readonly serverStartedAtMs?: number;
  /**
   Home folder holding `.claude/projects`; defaults to the runtime's home folder.
   */
  readonly homeFolder?: string;
  /**
   Logger receiving bounded-wait and refusal diagnostics.
   */
  readonly logger?: Logger;
  /**
   Milliseconds the finder waits for the call record; defaults to the measured bound.
   */
  readonly waitLimitMs?: number;
  /**
   Milliseconds between polls while waiting; defaults to the measured cadence.
   */
  readonly pollIntervalMs?: number;
}>;

//endregion Results

export type {
  CallingConversationFinderErrorKind,
  CallingConversationFoundBy,
  CallingConversationFoundIn,
  CallingConversationKind,
  FindCallingConversationOptions,
  FoundCallingConversation,
};
