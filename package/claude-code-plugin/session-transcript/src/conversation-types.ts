/**
 Message, skip and result shapes of the session-transcript conversation layer.

 The message kinds follow the record shapes the probe records show reaching the
 worker's context: user and queue-operation records, assistant thinking, text
 and tool calls, tool results joined to their calls, the compaction summary,
 project instructions and other harness attachments.

 @module
 */

import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';

/**
 Something the owner typed or queued during a turn.
 */
type OwnerMessage = Readonly<{
  /**
   Message kind.
   */
  readonly kind: 'owner-message';
  /**
   Owner text, from a `user` record or an enqueued `queue-operation` record.
   */
  readonly text: string;
  /**
   Whether the text arrived as the typed prompt or a mid-turn queue entry.
   */
  readonly delivery: 'typed' | 'mid-turn';
  /**
   Whether the source user record carried `isMeta: true`.
   */
  readonly isMeta: boolean;
}>;

/**
 A model reasoning block kept apart from its visible text.
 */
type ModelThinkingMessage = Readonly<{
  /**
   Message kind.
   */
  readonly kind: 'model-thinking';
  /**
   Thinking text from an assistant `thinking` block.
   */
  readonly text: string;
}>;

/**
 Visible text the model wrote.
 */
type ModelTextMessage = Readonly<{
  /**
   Message kind.
   */
  readonly kind: 'model-text';
  /**
   Visible text from an assistant `text` block.
   */
  readonly text: string;
}>;

/**
 Text of a tool result that stood in the record itself.
 */
type InlineToolResult = Readonly<{
  /**
   Result shape.
   */
  readonly kind: 'inline';
  /**
   Result text from the `tool_result` block content.
   */
  readonly text: string;
}>;

/**
 Full text of a tool result read from the session's `tool-results` folder.
 */
type FileToolResult = Readonly<{
  /**
   Result shape.
   */
  readonly kind: 'file';
  /**
   Path of the result file that was read.
   */
  readonly path: string;
  /**
   Complete file text, also when longer than 2,000 characters.
   */
  readonly text: string;
}>;

/**
 A tool result whose record named a result file that could not be read.
 */
type MissingToolResultFile = Readonly<{
  /**
   Result shape.
   */
  readonly kind: 'missing-file';
  /**
   Path the record's reference resolved to inside the session folder.
   */
  readonly path: string;
  /**
   Text the record itself held in place of the missing file.
   */
  readonly recordText: string;
}>;

/**
 Result joined to a tool call.
 */
type ToolResult =
  | InlineToolResult
    | FileToolResult
    | MissingToolResultFile;

/**
 A tool call with its name, input and joined result when the selected context holds one.
 */
type ToolCallMessage = Readonly<{
  /**
   Message kind.
   */
  readonly kind: 'tool-call';
  /**
   Tool use identifier from the `tool_use` block, when the block carried one.
   */
  readonly toolUseId?: string;
  /**
   Tool name from the `tool_use` block.
   */
  readonly name: string;
  /**
   Tool input from the `tool_use` block, kept as the parsed JSON value.
   */
  readonly input: unknown;
  /**
   Who made the call, such as `model` or `other` for a call made inside a script.
   */
  readonly madeBy?: string;
  /**
   Result joined to this call by its tool use identifier.
   */
  readonly result?: ToolResult;
}>;

/**
 Leading summary of the latest compaction boundary.
 */
type CompactionSummaryMessage = Readonly<{
  /**
   Message kind.
   */
  readonly kind: 'compaction-summary';
  /**
   Summary text from the compact summary user record.
   */
  readonly text: string;
}>;

/**
 Project instructions the session loaded, from an `instructions` attachment.
 */
type ProjectInstructionsMessage = Readonly<{
  /**
   Message kind.
   */
  readonly kind: 'project-instructions';
  /**
   Instruction text collected from the attachment's files or rendered form.
   */
  readonly text: string;
}>;

/**
 Another harness attachment found on the conversation chain.
 */
type AttachmentMessage = Readonly<{
  /**
   Message kind.
   */
  readonly kind: 'attachment';
  /**
   Attachment type the record named, when it named one.
   */
  readonly attachmentType?: string;
  /**
   Rendered attachment text the probe's rendered shape held, or an empty string.
   */
  readonly text: string;
}>;

/**
 One message in the worker's current context, in conversation order.
 */
type ConversationMessage =
  | OwnerMessage
    | ModelThinkingMessage
    | ModelTextMessage
    | ToolCallMessage
    | CompactionSummaryMessage
    | ProjectInstructionsMessage
    | AttachmentMessage;

/**
 Unknown record kinds that were skipped, counted by raw type string.
 */
type UnknownRecordKindSkip = Readonly<{
  /**
   Skip reason.
   */
  readonly reason: 'unknown-record-kind';
  /**
   Raw `type` string of the skipped record kind.
   */
  readonly recordType: string;
  /**
   How many records of that unknown kind were skipped.
   */
  readonly count: number;
}>;

/**
 Complete lines that could not become records.
 */
type UnreadableLineSkip = Readonly<{
  /**
   Skip reason.
   */
  readonly reason: 'unreadable-line';
  /**
   How many complete lines were unreadable.
   */
  readonly count: number;
}>;

/**
 A tool result file the record named but reading could not find.
 */
type MissingToolResultFileSkip = Readonly<{
  /**
   Skip reason.
   */
  readonly reason: 'missing-tool-result-file';
  /**
   Path the reference resolved to.
   */
  readonly path: string;
  /**
   Tool call identifier of the result record when it carried one.
   */
  readonly toolUseId?: string;
}>;

/**
 A tool result file the record named but reading failed with an error other than absence.
 */
type UnreadableToolResultFileSkip = Readonly<{
  /**
   Skip reason.
   */
  readonly reason: 'unreadable-tool-result-file';
  /**
   Path the reference resolved to.
   */
  readonly path: string;
  /**
   Caught failure text.
   */
  readonly errorText: string;
  /**
   Tool call identifier of the result record when it carried one.
   */
  readonly toolUseId?: string;
}>;

/**
 A result file reference that tried to leave the session's `tool-results` folder.
 */
type InvalidToolResultFilePathSkip = Readonly<{
  /**
   Skip reason.
   */
  readonly reason: 'invalid-tool-result-file-path';
  /**
   Reference text read from the result block.
   */
  readonly reference: string;
  /**
   Tool call identifier of the result record when it carried one.
   */
  readonly toolUseId?: string;
}>;

/**
 A parent link that named a record the file does not hold.
 */
type MissingParentRecordSkip = Readonly<{
  /**
   Skip reason.
   */
  readonly reason: 'missing-parent-record';
  /**
   Record whose parent link named the missing record, absent when that record carried no uuid.
   */
  readonly recordUuid?: string;
  /**
   Missing parent identifier.
   */
  readonly parentUuid: string;
}>;

/**
 A parent chain that revisited a record and was stopped to bound the walk.
 */
type ParentRecordLoopSkip = Readonly<{
  /**
   Skip reason.
   */
  readonly reason: 'parent-record-loop';
  /**
   Record whose parent link closed the loop, absent when that record carried no uuid.
   */
  readonly recordUuid?: string;
  /**
   Already-visited record the link named.
   */
  readonly repeatedUuid: string;
}>;

/**
 A tool result record whose tool call is outside the selected context.
 */
type ToolResultWithoutCallSkip = Readonly<{
  /**
   Skip reason.
   */
  readonly reason: 'tool-result-without-call';
  /**
   Tool call identifier the result record carried, absent when it carried none.
   */
  readonly toolUseId?: string;
}>;

/**
 A content block kind this layer does not turn into a message.
 */
type UnsupportedContentBlockSkip = Readonly<{
  /**
   Skip reason.
   */
  readonly reason: 'unsupported-content-block';
  /**
   Block type string the block carried.
   */
  readonly blockType: string;
  /**
   How many blocks of that kind were skipped.
   */
  readonly count: number;
}>;

/**
 Something the conversation layer did not include, with its reason.
 */
type ConversationSkip =
  | UnknownRecordKindSkip
    | UnreadableLineSkip
    | MissingToolResultFileSkip
    | UnreadableToolResultFileSkip
    | InvalidToolResultFilePathSkip
    | MissingParentRecordSkip
    | ParentRecordLoopSkip
    | ToolResultWithoutCallSkip
    | UnsupportedContentBlockSkip;

/**
 Options for reading what the worker's context holds from one session file.
 */
type ReadConversationContextOptions = Readonly<{
  /**
   Root session JSONL file or a subagent's own JSONL file under `subagents`.
   */
  readonly transcriptPath: string;
  /**
   Identifier of the record the conversation ends at; the newest record with a uuid is used when absent.
   */
  readonly endRecordUuid?: string;
  /**
   Logger receiving warnings about unknown kinds and unreadable lines.
   */
  readonly logger?: Logger;
}>;

/**
 Messages, skips and record-layer counts of one conversation read.
 */
type ConversationReadResult = Readonly<{
  /**
   Selected messages in conversation order.
   */
  readonly messages: readonly ConversationMessage[];
  /**
   Everything the layer skipped, each with its reason.
   */
  readonly skipped: readonly ConversationSkip[];
  /**
   Counts of unknown record kinds by raw type string.
   */
  readonly unknownKindCounts: ReadonlyMap<string, number>;
  /**
   Count of complete lines that were not session records.
   */
  readonly unreadableLineCount: number;
}>;

/**
 Options for finding the file of a session that holds one tool-call identifier.
 */
type FindSessionTranscriptFileWithToolCallOptions = Readonly<{
  /**
   Root session JSONL file of the session whose files are searched.
   */
  readonly sessionTranscriptPath: string;
  /**
   Tool call identifier to find.
   */
  readonly toolUseId: string;
  /**
   Logger receiving warnings about unknown kinds and unreadable lines while searching.
   */
  readonly logger?: Logger;
}>;

export type {
  AttachmentMessage,
  CompactionSummaryMessage,
  ConversationMessage,
  ConversationReadResult,
  ConversationSkip,
  FileToolResult,
  FindSessionTranscriptFileWithToolCallOptions,
  InlineToolResult,
  InvalidToolResultFilePathSkip,
  MissingParentRecordSkip,
  MissingToolResultFile,
  MissingToolResultFileSkip,
  ModelTextMessage,
  ModelThinkingMessage,
  OwnerMessage,
  ParentRecordLoopSkip,
  ProjectInstructionsMessage,
  ReadConversationContextOptions,
  ToolCallMessage,
  ToolResult,
  ToolResultWithoutCallSkip,
  UnknownRecordKindSkip,
  UnreadableToolResultFileSkip,
  UnreadableLineSkip,
  UnsupportedContentBlockSkip,
};
