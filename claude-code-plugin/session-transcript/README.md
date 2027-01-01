# @monochromatic-dev/claude-code-plugin-session-transcript

Record and conversation layer for Claude Code session files.

Status:
unapproved and non-final.
Written and checked by one Pi run,
with no independent review.
The record shapes come from the probe records and shape records named under "Known record kinds".
The unit tests use hand-written fixtures built from those shapes and hold no text from a real session.
The package's build,
type check,
lint and unit tests passed on 2026-12-20.
The request-log check command and its tests were added on 2026-12-20 over hand-written fixtures.
The backward read,
its counts,
its read byte range and the finder's end-first search were added on 2026-12-20,
with unit tests over hand-written fixtures.
The file-size and memory figures beside the read bounds are the 2026-12-20 measurements on a real machine
stated in the task brief;
they were not re-measured by this run.
No real Claude Code session was invoked for this work;
behavior claims below rest on the probe records,
the shape records,
and unit tests over hand-written fixtures,
which are stand-ins for real session files.
What is open is listed under "What the conversation layer leaves open".

## What it does

The package has two layers over the same Claude Code session JSONL file,
and a command that checks them.

The command typed in these recordings is `session-transcript-check-against-request-log`,
the package's bin,
which runs `node package/claude-code-plugin/session-transcript/src/cli.ts` in this repository;
the recorder stages the built `dist/final/node/cli.published.mjs` under that name.
The recordings use invented session files in the recorded home folder.
In the second recording the four `api-request-blob` records for the shown hashes follow the five lines `head` prints.
A report holds many counts,
so the recordings of a comparison save it to a file and print its first and last lines.

Check a session whose latest request log holds the same messages:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/claude-code-plugin/session-transcript/asset/readme/agree-with-latest-request-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/agree-with-latest-request-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/agree-with-latest-request-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/agree-with-latest-request-in-zsh-still-light.svg">
<img src="asset/readme/agree-with-latest-request-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: cat shows an invented session file, then session-transcript-check-against-request-log reports agreement with its request log and exit status 0.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/claude-code-plugin/session-transcript/asset/readme/agree-with-latest-request-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/agree-with-latest-request-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/agree-with-latest-request-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/agree-with-latest-request-in-bash-still-light.svg">
<img src="asset/readme/agree-with-latest-request-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: cat shows an invented session file, then session-transcript-check-against-request-log reports agreement with its request log and exit status 0.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/claude-code-plugin/session-transcript/asset/readme/agree-with-latest-request-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/agree-with-latest-request-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/agree-with-latest-request-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/agree-with-latest-request-in-fish-still-light.svg">
<img src="asset/readme/agree-with-latest-request-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: cat shows an invented session file, then session-transcript-check-against-request-log reports agreement with its request log and exit status 0.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/claude-code-plugin/session-transcript/asset/readme/agree-with-latest-request-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/agree-with-latest-request-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/agree-with-latest-request-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/agree-with-latest-request-in-pwsh-still-light.svg">
<img src="asset/readme/agree-with-latest-request-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: cat shows an invented session file, then session-transcript-check-against-request-log reports agreement with its request log and exit status 0.">
</picture>
</a>

</details>

Each picture opens the recording in a player where you can pause,
seek and copy the text.

Choose an earlier request with `--request early`:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/claude-code-plugin/session-transcript/asset/readme/check-an-earlier-request-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/check-an-earlier-request-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/check-an-earlier-request-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/check-an-earlier-request-in-zsh-still-light.svg">
<img src="asset/readme/check-an-earlier-request-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: head shows the first records of an invented session with two requests, then session-transcript-check-against-request-log --request early reports a tool-result-different disagreement and exit status 1.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/claude-code-plugin/session-transcript/asset/readme/check-an-earlier-request-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/check-an-earlier-request-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/check-an-earlier-request-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/check-an-earlier-request-in-bash-still-light.svg">
<img src="asset/readme/check-an-earlier-request-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: head shows the first records of an invented session with two requests, then session-transcript-check-against-request-log --request early reports a tool-result-different disagreement and exit status 1.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/claude-code-plugin/session-transcript/asset/readme/check-an-earlier-request-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/check-an-earlier-request-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/check-an-earlier-request-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/check-an-earlier-request-in-fish-still-light.svg">
<img src="asset/readme/check-an-earlier-request-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: head shows the first records of an invented session with two requests, then session-transcript-check-against-request-log --request early reports a tool-result-different disagreement and exit status 1.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/claude-code-plugin/session-transcript/asset/readme/check-an-earlier-request-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/check-an-earlier-request-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/check-an-earlier-request-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/check-an-earlier-request-in-pwsh-still-light.svg">
<img src="asset/readme/check-an-earlier-request-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: head shows the first records of an invented session with two requests, then session-transcript-check-against-request-log --request early reports a tool-result-different disagreement and exit status 1.">
</picture>
</a>

</details>

A file with no request log gets a short report and exit status 2:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/claude-code-plugin/session-transcript/asset/readme/report-no-request-log-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/report-no-request-log-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/report-no-request-log-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/report-no-request-log-in-zsh-still-light.svg">
<img src="asset/readme/report-no-request-log-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: cat shows an invented session file with no request log, then session-transcript-check-against-request-log reports status no-request-log and exit status 2.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/claude-code-plugin/session-transcript/asset/readme/report-no-request-log-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/report-no-request-log-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/report-no-request-log-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/report-no-request-log-in-bash-still-light.svg">
<img src="asset/readme/report-no-request-log-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: cat shows an invented session file with no request log, then session-transcript-check-against-request-log reports status no-request-log and exit status 2.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/claude-code-plugin/session-transcript/asset/readme/report-no-request-log-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/report-no-request-log-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/report-no-request-log-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/report-no-request-log-in-fish-still-light.svg">
<img src="asset/readme/report-no-request-log-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: cat shows an invented session file with no request log, then session-transcript-check-against-request-log reports status no-request-log and exit status 2.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/claude-code-plugin/session-transcript/asset/readme/report-no-request-log-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/report-no-request-log-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/report-no-request-log-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/report-no-request-log-in-pwsh-still-light.svg">
<img src="asset/readme/report-no-request-log-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: cat shows an invented session file with no request log, then session-transcript-check-against-request-log reports status no-request-log and exit status 2.">
</picture>
</a>

</details>

The record layer reads the file,
or a tail window of one,
as complete lines:

- A last line with no newline is left unread,
  because a live session is still writing it.
- A tail window drops its first line,
  which the window may have cut.
- Memory holds the longest line seen,
  not the file.

`readCompleteTranscriptLinesFromEnd` reads complete lines backwards from the end of the file.
Its first block takes the last 1 MiB (1,048,576 bytes);
each later block doubles the previous block size up to a 16 MiB (16,777,216 bytes) cap.
A line cut by a block boundary is assembled across the blocks that hold it before it is yielded.
Each yielded line carries its text and the byte offsets where the line starts and where its terminating newline sits.

Each complete non-blank line becomes one of three entries:

- a known-kind record,
  typed by the keys the probe records show for its kind;
- an unknown-kind record,
  kept with its raw `type` string and parsed object;
- an unreadable line,
  with a reason and the line text.

The reader counts unknown kinds by raw `type` string and counts unreadable lines,
reports both counts to its caller,
and logs one warning per unknown kind for the read,
with that kind's count,
through `@monochromatic-dev/logger-core`.
An unreadable line still warns as it is met.

The conversation layer,
`readConversationContext`,
answers what the worker's context holds at one record of a session or subagent file.
It reads the session file backwards from its end and stops when the chain closes and every
record the latest boundary names as kept is in hand:

- It starts at the record the caller names by uuid,
  or at the newest record carrying a uuid when none is named.
  A named record far from the end is found by reading back until its last occurrence in the file is met.
- It walks `parentUuid` links back to the start of the conversation
  or to the latest compaction boundary,
  whichever comes first.
- At a compaction boundary it reads back only until every record
  `compactMetadata.preservedMessages.uuids` names has been met,
  stopping at the earliest kept record.
- The backward read uses the record layer's blocks:
  the first block is the last 1 MiB,
  and each later block doubles up to 16 MiB.
  The bounds come from a measured session folder of 2026-12-20,
  whose largest 6.7 GB file carried about 760,000 conversation records taking about two thirds of its bytes
  ([the measurement record](../../../doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md#the-sizes-of-real-session-files-and-what-reading-them-whole-costs-2026-12-20t130430-0500)).
  The 1 MiB first step is about one six-thousandth of that file,
  and the 16 MiB cap bounds one temporary block while reaching its roughly 4.5 GB of
  conversation records in about 280 reads.
- An end record far from the end costs the blocks back to it,
  a conversation never compacted costs the blocks back to its start,
  and a kept record lying far before the boundary costs the blocks back to the earliest kept record.
  Memory holds the retained conversation records,
  the longest line and one block,
  not the parts of the file the conversation does not need.
- At a compaction boundary it does not follow `logicalParentUuid`.
  It reads `compactMetadata.preservedMessages.uuids` for the records written
  before the boundary that the model still receives.
  The result order is:
  the attachments the parent chain holds between the boundary and the summary,
  the summary,
  the preserved records in file order
  (the preserved list's own order is ignored),
  then what the chain holds after the summary.
  A preserved identifier the file does not hold is reported with reason `missing-preserved-record`.
- It returns the messages in that order.

Records that cannot take part in a conversation are counted by raw kind in
`nonConversationKindCounts` and dropped as soon as their line is parsed,
never kept.
Every known kind other than `assistant`,
`user`,
`attachment` and `system` is such a kind,
including the request log (`api-request`,
`api-request-blob`,
`api-request-shape`,
`api-request-route`,
`data-flow-records`) and the bookkeeping kinds.

`unknownKindCounts`,
`unreadableLineCount`,
the record-layer skip entries and `nonConversationKindCounts` cover only the complete lines in `readByteRange`,
from `startByte` where the earliest parsed line starts through `endByte` just past the last parsed line's newline.
Lines before `startByte` are not parsed and add no counts,
skips or messages.

Each returned message is one of:

- `user-message`:
  text from a `user` record (string content or `text` blocks).
  `from` is the record's `origin.kind` when it states one;
  otherwise `meta` when the record carries `isMeta: true`;
  otherwise `unknown`.
  A record with no `origin` is never called the owner's or human on its role alone.
  The headless `claude -p` user record in `probes-of-the-calling-session.md` Question 4 carries no `origin` field,
  so that rule gives it `unknown`.
  `isMeta` is kept from the record.
  No message comes from a `queue-operation` record.
- `compaction-summary`:
  the `user` record marked `isCompactSummary: true`,
  with `from` `compaction-summary`.
- `model-thinking`:
  thinking prose of an assistant `thinking` block,
  kept apart from visible text.
- `model-text`:
  visible text of an assistant message,
  whether string content or `text` blocks.
- `tool-call`:
  name,
  input and `toolUseId` of an assistant `tool_use` or `server_tool_use` block,
  with `madeBy` when the record carries one and `result` when a result joins it.
  An `advisor_tool_result` block joins its call as an `encrypted` result whose text says it cannot be read,
  with its content type when it named one.
  Two tool calls written side by side each keep their own result,
  even when the first result record branches off its call record.
  An assistant record marked `madeBy: other` (a call a script made),
  and the results of its calls,
  are left out and reported together in a `script-made-tool-call` skip with `count` and `resultCount`.
- `project-instructions`:
  text of an `attachment` record whose attachment type is `instructions`,
  read from its `rendered` form.
- `attachment`:
  any other attachment record that carries `rendered`,
  with its attachment type,
  text from `rendered`,
  `renderedRole` when the record states it,
  and its provenance.
  `from` is the attachment payload's `origin.kind` when it states one,
  otherwise `attachment`;
  `isMeta` is kept from the payload.
  So a `queued_command` attachment is returned with the origin kind that says
  who sent it (`human`,
  `peer` or `task-notification`).
  An attachment record without `rendered` is left out.

A `poll_events` attachment without `pollCall`,
whose `parentUuid` names a tool result record,
is not returned as its own message unless it also has `rendered`.
Its `envelopes` join the result of that record's `Poll` call (or its only call) as `pollEventsFromAttachment`,
holding `source: 'attachment'`,
the attachment's uuid when it carried one,
and the envelopes.

A tool result whose record text contains `Output has been saved to <path>.`
is read from the session's `tool-results` folder.
The result carries the whole file text,
with no per-result truncation,
and its tail survives past 2,000 characters.
A reference outside the session's `tool-results` folder is refused.

`findSessionTranscriptFileWithToolCall` says which file of a session holds a tool-call id.
It searches the root session file first,
then each `.jsonl` file under the session's `subagents` folder in name order.
Each file is read backwards from its end,
because a call being made now is at the end,
and the search stops at the first match met.
It matches only a complete assistant record whose `tool_use` or `server_tool_use` block holds the id,
so a partial trailing line or a `call-started` record cannot confirm a match.

The conversation layer reports what it skipped with its reason,
and counts non-conversation records dropped in `nonConversationKindCounts`:

- unknown record kinds,
  counted by raw type string;
- unreadable complete lines,
  counted;
- a tool result file that is missing,
  unreadable,
  or referenced outside `tool-results`;
- a preserved message identifier the compaction boundary names but the file does not hold;
- assistant records a script made and the results of their calls,
  counted;
- a parent link naming a record the file does not hold;
- a parent link that revisits a record,
  which stops the walk;
- a tool result whose call is not in the selected context or carries no id;
- a content block kind outside the shapes this layer translates,
  counted by block type.

A named end record absent from the file raises `ConversationEndRecordNotFoundError`.
A tool-call id held by no searched file raises `ToolCallTranscriptFileNotFoundError`.

A subagent's conversation is read by passing its own file under the session's `subagents` folder.
The session folder,
which owns `tool-results`,
is derived from that file's path.

## What the conversation layer leaves open

These shapes are not shown whole by the probe records,
so the layer does not claim them:

- What `isVisibleInTranscriptOnly: true` on a compaction summary means for a request.
  The session's first request after a compaction held the summary,
  so the layer sends it.
- Whether `compactMetadata.preservedMessages.allUuids` ever differs from `uuids`.
  The observed session held the same list twice;
  the layer reads `uuids` only.
- Where the kept messages sit among attachments written after the compaction summary.
  The session's request log placed kept records before those attachments;
  this layer follows that placement.
- The full key list of a `tool_use` or `tool_result` block.
  The layer reads `id`,
  `name`,
  `input`,
  `tool_use_id` and `content`,
  the fields the probe records show the call's name,
  input and id through.
  An `is_error` flag is read as a known key but does not change the message kind.
- The shape of `rendered` for attachment types other than `instructions`.
  The layer reads a string or array entries carrying `content` or `text`.
- Result file wording other than the probe's `Output has been saved to <path>.` marker.
  The path ends at whitespace,
  a quote or the text end,
  and trailing punctuation is stripped,
  so a saved path containing spaces is not supported.
- How a subagent call is traced when a subagent is nested or several subagents run at once.
  The finder searches only the root file and direct `.jsonl` files under `subagents`,
  sorted by name,
  and returns the first match.
- Which `origin` kinds exist beyond `human`,
  `peer` and `task-notification`.
  The layer keeps the raw `origin.kind` string,
  and uses `unknown` for a record
  that states no origin and no `isMeta`.
- Whether `promptSource`,
  `rowSource` or other user-record fields can identify a sender
  when `origin` is absent.
  The layer does not infer a sender from them.
- How an encrypted `advisor_tool_result` could be read.
  The layer returns only its content type string and a statement that it cannot be read.
- How several `poll_events` attachments or several non-`Poll` calls share one result record.
  The layer picks a call named `Poll`,
  or the only call from that result record.
- Whether a `poll_events` attachment with `pollCall` also reaches the model directly.
  The layer does not join it to a result and leaves it out when it has no `rendered`.
- Whether every attachment type reaches the model as rendered text.
  The layer returns only attachment records that carry `rendered`.
- Whether an `isMeta: true` user record is owner text.
  The layer returns its record-derived `from` and keeps `isMeta: true` so a caller can decide.
- Whether the worker's last request can be rebuilt from `api-request` and `api-request-blob` records.
  The layer does not use them;
  the request-log check command reads them only as a check.
- How several scripts running at once or duplicate tool-call ids are ordered.
  When the same `toolUseId` appears twice in selected assistant records,
  the first record is kept.
- Branch order inside a conversation.
  Records on the parent chain,
  preserved records,
  and tool results for calls on that chain are ordered as stated above;
  any other branch off the chain is left out.
- Which record ends a conversation when none is named and the file ends with a record that carries no uuid.
  The layer uses the newest record that carries a uuid.

## Known record kinds

The known kinds and their keys come from
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md`,
`probes-of-the-server-environment-and-the-session-fork.md`,
and `shapes-of-the-records-in-an-interactive-code-mode-session.txt`:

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
- `mode`
- `permission-mode`
- `repl-mode`
- `ai-title`
- `file-history-snapshot`
- `file-history-delta`
- `frame-link`
- `agent-name`
- `worktree-state`
- `relocated`

The four older bookkeeping kinds `frame-link`,
`agent-name`,
`worktree-state` and `relocated` come from the 2026-12-20 recorded-session read that met them while
parsing older session files;
those records carried no `uuid`,
`parentUuid` or message.
The unit fixtures copy one record of each,
with long string values shortened.

The bookkeeping kinds (`mode`,
`permission-mode`,
`repl-mode`,
`ai-title`,
`file-history-snapshot`,
`file-history-delta`,
`frame-link`,
`agent-name`,
`worktree-state` and `relocated`) never reach the model and produce no conversation message;
the conversation layer counts and drops them in `nonConversationKindCounts` like the other bookkeeping kinds.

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
context.nonConversationKindCounts;
context.readByteRange;

const file = await findSessionTranscriptFileWithToolCall({
  sessionTranscriptPath: '/path/to/session.jsonl',
  toolUseId: 'toolu_fixture',
});
```

`parseTranscriptLine` classifies one complete line without touching the filesystem.
`readCompleteTranscriptLines` yields complete lines alone for a caller that reads them for another purpose.

## Checking the layer against the session's own request log

The command `session-transcript-check-against-request-log` compares what
`readConversationContext` returns for a session file against one request of that
file's own `api-request` and `api-request-blob` log.
It prints a JSON report of counts,
kinds,
booleans and a verdict only.
It never prints session text.

```sh
# package/claude-code-plugin/session-transcript/README.md
session-transcript-check-against-request-log --request latest /path/to/session.jsonl
session-transcript-check-against-request-log --session-file /path/to/session.jsonl --request early
```

The command takes the session file as the first positional argument or through `--session-file`.
`--request` chooses one logged request:

- `early`:
  the last complete request before the first request with a missing blob,
  or the first complete request when every request is complete.
- `first-after-latest-compaction`:
  the first complete request after the latest `compact_boundary` record,
  or the first complete request when no boundary exists.
- `latest`:
  the last complete request in the file (the default).

The comparison replays `keep` and `tail` across the file's `api-request` records
and compares only a request whose every message hash has an `api-request-blob` record.
The report says plainly when the file has no request log or no comparable request:

- status `no-request-log` when the file holds no `api-request` records;
- status `no-comparable-request` when every replayed request names a missing blob,
  or the selected request is not comparable.

Exit status is `0` for agreement,
`1` for disagreement and `2` when no request can be compared or the arguments are wrong.
The command reads the conversation layer up to the newest conversation record
written before the compared request and reports:

- `toolCalls`:
  request calls against returned calls by identifier and order,
  missing and extra counts,
  and returned calls a script made (`madeBy: other`
  or a `repl_` identifier).
- `harnessAdded`:
  missing `Poll` calls whose identifier starts with `poll_` and
  whose result text returned event or notice text holds.
- `toolResults`:
  results equal to the request,
  held beside the result in attached poll events or queued notices,
  held inside the returned result payload,
  different,
  or whose call is missing;
  `unexpectedCallMissing` leaves out harness-added `poll_` calls.
  An event is compared without the `nonce` attribute of its `<event>` tag,
  which the harness stamps anew at each delivery and no record keeps;
  when a line that begins with that tag is still not found,
  the text after the tag is looked for,
  because a queued notice is recorded without the event frame around it.
- `thinking` and `modelText`:
  request counts against returned counts and exact text matches.
- `texts`:
  texts sent in the user and system roles,
  found exactly,
  found inside a longer returned text,
  assembled from several returned texts,
  or missing by role.
- `extraTexts`:
  returned non-thinking texts the request does not hold,
  counted by message kind.
- `who`:
  records in the request's context that say a human wrote them against
  returned messages whose provenance names the owner or human.
- `layerSkips`:
  conversation-layer skips counted by reason.
- `disagreementKinds`:
  the kinds that made the verdict a disagreement.

A `Poll` result whose record text differs from the request is compared line by
line with returned event and notice text;
lines of thirty or more characters are checked first,
with shorter lines checked when no longer line exists.
A text sent in the system role may be assembled from returned texts;
pieces of at least twenty characters are removed from it and only whitespace may remain.
These are the matching rules the comparison keeps from the evidence recorded in
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md`.

The library exports `compareSessionTranscriptAgainstRequestLog` with the same
report for callers that do not run the command.

The command and library are outside the conversation layer:
the layer still does not use request-log records as a source.
Its tests use hand-written fixtures built from the record shapes and cover agreement,
each disagreement kind,
a file with no comparable request and a file with no request log.

## Validation

Run package validation from the repository root:

```sh
# package/claude-code-plugin/session-transcript/README.md
pants --no-pantsd export-codegen //package/claude-code-plugin/session-transcript:build
pants --no-pantsd export-codegen //package/claude-code-plugin/session-transcript:test.unit
pants --no-pantsd export-codegen //package/claude-code-plugin/session-transcript:lint
pants --no-pantsd export-codegen //package/claude-code-plugin/session-transcript:lint.types
```
