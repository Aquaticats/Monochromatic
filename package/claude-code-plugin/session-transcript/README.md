# @monochromatic-dev/claude-code-plugin-session-transcript

Record and conversation layer for Claude Code session files.

Status:
unapproved and non-final.
Written and checked by one Pi run, with no independent review.
The record shapes come from the probe records named under "Known record kinds".
The unit tests use hand-written fixtures built from those shapes and hold no text from a real session.
The package's build, type check, lint and unit tests passed on 2026-12-20.
No real Claude Code session was invoked for this work;
behavior claims below rest on the probe records and on unit tests over hand-written fixtures,
which are stand-ins for real session files.
What is open is listed under "What the conversation layer leaves open".

## What it does

The package has two layers over the same Claude Code session JSONL file.

The record layer reads the file, or a tail window of one, as complete lines:

- A last line with no newline is left unread, because a live session is still writing it.
- A tail window drops its first line, which the window may have cut.
- Memory holds the longest line seen, not the file.

Each complete non-blank line becomes one of three entries:

- a known-kind record, typed by the keys the probe records show for its kind;
- an unknown-kind record, kept with its raw `type` string and parsed object;
- an unreadable line, with a reason and the line text.

The reader counts unknown kinds by raw `type` string and counts unreadable lines,
reports both counts to its caller, and logs warnings through
`@monochromatic-dev/logger-core`.

The conversation layer, `readConversationContext`,
answers what the worker's context holds at one record of a session or subagent file:

- It starts at the record the caller names by uuid,
  or at the newest record carrying a uuid when none is named.
- It walks `parentUuid` links back to the start of the file
  or to the latest compaction boundary, whichever comes first.
- At a compaction boundary it stops, never follows `logicalParentUuid`,
  and leaves records written before the boundary out of the result.
- It returns the messages in conversation order.

Each returned message is one of:

- `owner-message`:
  text the owner typed in a `user` record (string content or `text` blocks),
  or text enqueued by a `queue-operation` record with `operation` `enqueue`
  and string `content`, marked `delivery` `mid-turn`.
  A `user` record carrying `isMeta: true` is kept with `isMeta: true`.
- `compaction-summary`:
  the `user` record marked `isCompactSummary: true`; it leads the result when the walk stopped at a boundary.
- `model-thinking`:
  thinking prose of an assistant `thinking` block, kept apart from visible text.
- `model-text`:
  visible text of an assistant message, whether string content or `text` blocks.
- `tool-call`:
  name, input and `toolUseId` of an assistant `tool_use` block,
  with `madeBy` when the record carries one and `result` when a `tool_result` joins it.
  Two tool calls written side by side each keep their own result,
  even when the first result record branches off its call record.
  A call made inside a script appears once,
  and its `call-started` marker is not turned into a second call.
- `project-instructions`:
  text of an `attachment` record whose attachment type is `instructions`,
  read from `attachment.files[].content` or, when that is empty, `rendered[].content`.
- `attachment`:
  any other attachment record, with its attachment type when it names one
  and the text of `rendered` entries.

A tool result whose record text contains
`Output has been saved to <path>.`
is read from the session's `tool-results` folder.
The result carries the whole file text, with no per-result truncation,
and its tail survives past 2,000 characters.
A reference outside the session's `tool-results` folder is refused.

`findSessionTranscriptFileWithToolCall` says which file of a session holds a tool-call id.
It searches the root session file first,
then each `.jsonl` file under the session's `subagents` folder in name order.
It matches only a complete assistant record whose `tool_use` block holds the id,
so a partial trailing line or a `call-started` record cannot confirm a match.

The conversation layer reports what it skipped with its reason:

- unknown record kinds, counted by raw type string;
- unreadable complete lines, counted;
- a tool result file that is missing, unreadable, or referenced outside `tool-results`;
- a parent link naming a record the file does not hold;
- a parent link that revisits a record, which stops the walk;
- a tool result whose call is not in the selected context or carries no id;
- a content block kind outside the shapes this layer translates, counted by block type.

A named end record absent from the file raises `ConversationEndRecordNotFoundError`.
A tool-call id held by no searched file raises `ToolCallTranscriptFileNotFoundError`.

A subagent's conversation is read by passing its own file under the session's `subagents` folder.
The session folder, which owns `tool-results`, is derived from that file's path.

## What the conversation layer leaves open

These shapes are not shown whole by the probe records,
so the layer does not claim them:

- The full key list of a `tool_use` or `tool_result` block.
  The layer reads `id`, `name`, `input`, `tool_use_id` and `content`,
  the fields the probe records show the call's name, input and id through.
  An `is_error` flag is read as a known key but does not change the message kind.
- The shape of `rendered` for attachment types other than `instructions`.
  The layer reads a string or array entries carrying `content` or `text`.
- Result file wording other than the probe's `Output has been saved to <path>.` marker.
  The path ends at whitespace, a quote or the text end, and trailing punctuation is stripped,
  so a saved path containing spaces is not supported.
- How a subagent call is traced when a subagent is nested or several subagents run at once.
  The finder searches only the root file and direct `.jsonl` files under `subagents`,
  sorted by name, and returns the first match.
- Where a `queue-operation` record sits in the parent chain.
  The layer reads it as a mid-turn message when its file position lies between the selected
  chain's oldest and newest records.
- Whether every attachment type reaches the model as rendered text.
  The layer returns each attachment record's rendered text under its own message kind.
- Whether an `isMeta: true` user record is owner text.
  The layer keeps it as an owner message with `isMeta: true` so a caller can decide.
- Whether the worker's last request can be rebuilt from `api-request` and `api-request-blob` records.
  The layer does not use them.
- How several scripts running at once or duplicate tool-call ids are ordered.
  When the same `toolUseId` appears twice in selected assistant records, the first record is kept.
- Branch order inside a conversation.
  Records on the parent chain and tool results for calls on that chain are ordered by file position;
  any other branch off the chain is left out.
- Which record ends a conversation when none is named and the file ends with a record that carries no uuid.
  The layer uses the newest record that carries a uuid.

## Known record kinds

The known kinds and their keys come from
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md`
and
`probes-of-the-server-environment-and-the-session-fork.md`:

- `assistant`
- `user`
- `attachment`
- `queue-operation`
- `session-owner`
- `api-request-route`
- `data-flow-records`
- `atis-latch`
- `api-request-shape`
- `api-request-blob`
- `api-request`
- `last-prompt`
- `call-started`
- `tools-used`
- `cost-state`
- `system`
- `derived-from`

## Usage

```ts
// package/claude-code-plugin/session-transcript/README.md
import {
  findSessionTranscriptFileWithToolCall,
  readConversationContext,
  readSessionTranscript,
  type ConversationMessage,
  type TranscriptEntry,
} from '@monochromatic-dev/claude-code-plugin-session-transcript/ts';

const entries: TranscriptEntry[] = [];
const summary = await readSessionTranscript({
  transcriptPath: '/path/to/session.jsonl',
  tailBytes: 262_144,
  onEntry: function collect(entry) {
    entries.push(entry);
  },
});

const context = await readConversationContext({
  transcriptPath: '/path/to/session.jsonl',
  endRecordUuid: 'assistant-uuid-1',
});
const messages: readonly ConversationMessage[] = context.messages;
context.skipped;
context.unknownKindCounts;
context.unreadableLineCount;

const file = await findSessionTranscriptFileWithToolCall({
  sessionTranscriptPath: '/path/to/session.jsonl',
  toolUseId: 'toolu_fixture',
});
```

`parseTranscriptLine` classifies one complete line without touching the filesystem.
`readCompleteTranscriptLines` yields complete lines alone for a caller that reads
them for another purpose.

## Validation

Run package validation from the repository root:

```sh
# package/claude-code-plugin/session-transcript/README.md
pants --no-pantsd export-codegen //package/claude-code-plugin/session-transcript:build
pants --no-pantsd export-codegen //package/claude-code-plugin/session-transcript:test.unit
pants --no-pantsd export-codegen //package/claude-code-plugin/session-transcript:lint
pants --no-pantsd export-codegen //package/claude-code-plugin/session-transcript:lint.types
```
