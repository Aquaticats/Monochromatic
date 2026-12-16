/**
 Transcript record types.
 
 Hooks receive `transcript_path` and routinely read the session's JSONL to
 recover state the event payload does not carry. These types describe the
 fields such readers narrow on, so every reader shares one shape instead of
 redeclaring a partial view per call site.
 
 Partial by design: a transcript record carries far more than this, and
 widening the type to cover everything would weaken the narrowing readers rely
 on. Add fields here when a reader needs them.
 
 @module
 */

//region Transcript records

/**
 One content block inside a message.
 
 Assistant messages carry an array of these; user messages carry either an
 array or a plain string, which is why {@link TranscriptRecord} admits both.
 */
type TranscriptContentBlock = {
  /**
   Block kind, such as `text`, `tool_use`, or `tool_result`.
   */
  readonly type?: string;

  /**
   Tool name, present on `tool_use` blocks.
   */
  readonly name?: string;

  /**
   Rendered text, present on `text` blocks.
   */
  readonly text?: string;

  /**
   Identifier of a `tool_use` call, referenced by the answering `tool_result`.
   */
  readonly id?: string;

  /**
   Reasoning text, present on `thinking` blocks.

   Stays on this machine: readers never send it to an external provider,
   and records derived from it carry hashes and indexes instead of text.
   */
  readonly thinking?: string;

  /**
   Tool arguments, present on `tool_use` blocks.
   
   Values stay `unknown` so each reader narrows the arguments it cares about
   rather than trusting a shape this type cannot verify.
   */
  readonly input?: Readonly<Record<string, unknown>>;

  /**
   Identifier of the call a `tool_result` block answers.
   */
  readonly tool_use_id?: string;

  /**
   Whether a `tool_result` block reports a failed call.
   */
  readonly is_error?: boolean;

  /**
   Body of a `tool_result` block: plain text, or blocks of its own.
   */
  readonly content?: string | readonly TranscriptContentBlock[];
};

/**
 One entry of a `data-flow-records` record, Claude Code's undocumented ledger of tool calls.

 Values stay `unknown` so each reader narrows the fields it reads, since nothing documents
 this record.
 */
type TranscriptDataFlowEntry = {
  /**
   Tool that was called, such as `AskUserQuestion`.
   */
  readonly tool_name?: unknown;

  /**
   Call the entry belongs to: the tool call itself, or the `REPL` call whose script made it.
   */
  readonly tool_use_id?: unknown;

  /**
   Position of the call among the calls one Code Mode script made; absent on a direct call.
   */
  readonly inner_call_index?: unknown;
};

/**
 One record from a session transcript.
 
 Every field is optional because the JSONL mixes record kinds: user turns,
 assistant turns, tool results, attachments, and session metadata all share
 the file.
 */
type TranscriptRecord = {
  /**
   Record kind, such as `user`, `assistant`, or `attachment`.
   */
  readonly type?: string;

  /**
   Queue action on a `queue-operation` record: `enqueue`, `dequeue`, or `remove`.
   */
  readonly operation?: string;

  /**
   Queued text on a `queue-operation` record, such as a `<task-notification>` block.

   Absent on a `dequeue`, which takes the head of the queue without naming it.
   */
  readonly content?: string;

  /**
   `true` for records belonging to a subagent branch rather than the main thread.
   */
  readonly isSidechain?: boolean;

  /**
   `true` for the synthetic records Claude Code writes for a Code Mode script's inner tool calls and results.
   */
  readonly isVirtual?: boolean;

  /**
   Who produced the record; `kind` is `human` for a turn the user typed.
   */
  readonly origin?: {
    /**
     Producer of this record.
     */
    readonly kind?: string;
  };

  /**
   Result payload attached to a tool-result record.
   
   Present only on tool results, which makes its absence a reliable test for
   a record being a genuine turn rather than a tool result.
   */
  readonly toolUseResult?: {
    /**
     Task envelope returned by task-management tools.
     */
    readonly task?: {
      /**
       Identifier assigned to the task.
       */
      readonly id?: unknown;
    };

    /**
     Sections of a `ListAgents` result, including the `sessions` section whose rows carry a peer's status.

     Left `unknown` so readers check each row and status before reading them.
     */
    readonly sections?: unknown;
  };

  /**
   Entries of a `data-flow-records` record.

   An entry carrying `inner_call_index` is a tool that a Code Mode script called from inside the
   `REPL` call its `tool_use_id` names.
   */
  readonly records?: readonly TranscriptDataFlowEntry[];

  /**
   Payload of an `attachment` record.
   */
  readonly attachment?: {
    /**
     Attachment kind, such as `poll_events` for events delivered to the model.
     */
    readonly type?: string;

    /**
     Delivered event texts on a `poll_events` attachment, each opening with an `<event>` tag.

     Left `unknown` so readers check each entry is a string before reading it.
     */
    readonly envelopes?: readonly unknown[];

    /**
     Who queued the command on a `queued_command` attachment.

     `kind` is `human` for a message the user typed while a turn ran, `task-notification` for a finished task, and
     `peer` for another session's message (Claude Code 2.1.336, session `85326c97`, 2026-12-05).
     */
    readonly origin?: {
      /**
       Producer of the queued command.
       */
      readonly kind?: string;
    };
  };

  /**
   Message body, absent on attachments and session metadata.
   */
  readonly message?: {
    /**
     Message content, a string for hook feedback and an array otherwise.
     */
    readonly content?: string | readonly TranscriptContentBlock[];
  };
};

//endregion

export type {
  TranscriptContentBlock,
  TranscriptDataFlowEntry,
  TranscriptRecord,
};
