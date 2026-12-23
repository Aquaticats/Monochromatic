# Claude Code 2.1.353 Code Mode session records differ from what reaches the model

Unapproved and non-final.
Written 2026-12-20T16:58:00-05:00 by one Pi run from the 2026-12-20 handover records and the package source.
No independent reviewer checked it,
and the owner has not accepted it.
What was checked:
the named unit tests passed,
and the handover records that measured real session files.
What is open is listed under "What the package leaves open".
Evidence citations name records in `doc/handover/claude-code-mcp-advisor-grilling-evidence/` by file name;
package source citations use the full path at first mention and the file name after.

## Symptom

A reader that turns Code Mode session records into model messages at face value returns extra messages
and loses event text the model did see:

- An `assistant` record with `madeBy` `other` and its `user` tool result are a script's own tool call and result.
  They never reach the model;
  the script's result reaches it instead
  (`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md`
  lines 478-481).
- A `Poll` result record can say there were no events while the request sent event text,
  held in an `attachment` of type `poll_events` with no `pollCall` field and `endsRequest` true
  (`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md`
  lines 483-495;
  `doc/handover/claude-code-mcp-advisor-grilling-evidence/how-poll-events-reach-the-model-in-an-interactive-session.txt`
  lines 1-19).
- An `attachment` record reaches the model only when it carries `rendered`.
  The frequent `hook_success` and `poll_events` attachments carry neither
  (`probes-of-the-server-environment-and-the-session-fork.md:376-380`).
- A `queue-operation` record is bookkeeping,
  not a message.
  What reached the model from the queue is a `queued_command` attachment carrying `origin` with a `kind`,
  `commandMode` and the rendered text
  (`probes-of-the-server-environment-and-the-session-fork.md:430-438`).

The reader therefore misses the event text of such a Poll result and can report script calls,
unrendered attachments and queue bookkeeping as content the model never held.
No error is raised;
the records are valid JSON and merely relate to the request differently than they suggest.

## Root cause

Claude Code 2.1.353 is distributed as a compiled ELF binary at `~/.local/share/claude/versions/2.1.353`;
its source is not published,
and no hosted selection link exists for the local binary.
The field names appear in its bundled string table
(`grep -abo 'poll_events' ~/.local/share/claude/versions/2.1.353` finds one at byte 99329594),
and the record shapes and request log in this section come from real session files written by that version.

The prior reading,
that every record with a `tool_use` block or an attachment is content the model received,
was wrong:
the first request after the compaction holds no block from a script's call
(`probes-of-the-server-environment-and-the-session-fork.md:478-481`;
`the-first-request-after-a-compaction-mapped-to-the-session-records.txt:171`)
and an attachment without `rendered` reached no model
(`probes-of-the-server-environment-and-the-session-fork.md:376-380`).

### A script's calls and results

In Code Mode the model's tools are `REPL` and `Poll`,
and a script can call tools through the script interface.
Probe six recorded a call made from a script:
while the call ran,
no record held its identifier,
and after the server answered,
an `assistant` record marked `madeBy` `other` and a `user` record held it
(`probes-of-the-server-environment-and-the-session-fork.md:264-289`).
The `assistant` record shape has `isVirtual: true` and `madeBy: "other"`.
The shape record gives that at lines 711-715 of
`doc/handover/claude-code-mcp-advisor-grilling-evidence/shapes-of-the-records-in-an-interactive-code-mode-session.txt`:

```text
# doc/handover/claude-code-mcp-advisor-grilling-evidence/shapes-of-the-records-in-an-interactive-code-mode-session.txt
 "isApiErrorMessage": false,
 "isVirtual": true,
 "visibleToRemoteClients": true,
 "session_id": "<string of 36 characters>",
 "madeBy": "other",
```

The first request after the compaction has no block from a script's call:
every `tool_use` block names an `assistant` record with `madeBy` `model`,
and a script's calls and their results never reach the model,
which sees the script's own result instead
(`probes-of-the-server-environment-and-the-session-fork.md:478-481`;
`doc/handover/claude-code-mcp-advisor-grilling-evidence/the-first-request-after-a-compaction-mapped-to-the-session-records.txt:171`).

The package's message build collects the identifiers of calls made by records with `madeBy` `other`
and skips those assistant records and their results
(`package/claude-code-plugin/session-transcript/src/conversation-messages.ts:73-97`):

```ts
// package/claude-code-plugin/session-transcript/src/conversation-messages.ts:146-154
  for (const record of records) {
    if (record.type === 'assistant') {
      if (record.madeBy === 'other') continue;
      appendAssistantRecord({
        record,
        state,
      },);
      continue;
    }
```

and a `tool_result` whose identifier belongs to a script's call is omitted with a counted skip:

```ts
// package/claude-code-plugin/session-transcript/src/conversation-user-messages.ts:242-248
    if (block.type === 'tool_result') {
      if (isString(block.tool_use_id,)
        && state.scriptToolUseIds
          .has(block.tool_use_id,)) {
        state.omittedScriptResultCount += 1;
        continue;
      }
```

The build reports both omissions together as the skip reason `script-made-tool-call`
(`conversation-messages.ts:171-178`;
`package/claude-code-plugin/session-transcript/src/conversation-types.ts:388-401`).

### Poll events outside the Poll result text

A `Poll` result record holds a short `tool_result`,
while the events that reached the model sit in a separate `attachment` record of type `poll_events`.
That attachment has `parentUuid` naming the `Poll` result,
has no `pollCall` field,
has `endsRequest: true`,
and holds the events in `envelopes`.
The shape record gives that at lines 1274-1296 of
`doc/handover/claude-code-mcp-advisor-grilling-evidence/shapes-of-the-records-in-an-interactive-code-mode-session.txt`:

```text
# doc/handover/claude-code-mcp-advisor-grilling-evidence/shapes-of-the-records-in-an-interactive-code-mode-session.txt
{
 "parentUuid": "<string of 36 characters>",
 "isSidechain": false,
 "attachment": {
  "type": "poll_events",
  "envelopes": [
   "<string of 225 characters>"
  ],
  "kinds": [
   "<string of 9 characters>"
  ],
  "toolsUsed": [
   "<string of 4 characters>",
   "<string of 5 characters>"
  ],
  "remainingWakeCount": "<number>",
  "timestamp": "<string of 24 characters>",
  "sentAtMs": "<number>",
  "provenance": [
   null
  ],
  "endsRequest": true
 },
```

In the recorded session,
the request sent event text where the `Poll` result record said there were no events,
and `the-first-request-after-a-compaction-mapped-to-the-session-records.txt` marks such results
as text that differs from the record
(`probes-of-the-server-environment-and-the-session-fork.md:483-495`;
`the-first-request-after-a-compaction-mapped-to-the-session-records.txt:15`).
The package defers a `poll_events` attachment without `pollCall` until it can join it to the result record
its parent link names
(`package/claude-code-plugin/session-transcript/src/conversation-assistant-and-attachment-messages.ts:289-295`):

```ts
// package/claude-code-plugin/session-transcript/src/conversation-assistant-and-attachment-messages.ts:289-295
  if ((attachmentType === 'poll_events')
    && (attachment !== NO_ATTACHMENT_PAYLOAD)
    && (attachment.pollCall === undefined)
    && isString(record.parentUuid,)
    && (record.parentUuid
      .length
      > 0)) {
```

then joins the envelopes to a call named `Poll` or the only call from that result record
(`conversation-assistant-and-attachment-messages.ts:405-431`):

```ts
// package/claude-code-plugin/session-transcript/src/conversation-assistant-and-attachment-messages.ts:405-431
    const chosenIndex = poll.index
      ?? (candidates.length === 1 ? candidates[0] : undefined);
    if (chosenIndex === undefined) continue;
    /**
     Chosen tool call message before the poll events are attached.
     */
    const chosen = state.messages[chosenIndex];
    if ((chosen === undefined) || (chosen.kind !== 'tool-call')) continue;
    if ((chosen.result === undefined)
      || (chosen.result
        .kind
        !== 'inline')) continue;
    /**
     Poll events field carrying the attachment's envelopes.
     */
    const pollEvents: PollEventsFromAttachment = {
      source: 'attachment',
      ...(pending.attachmentUuid === undefined ? {} : { attachmentUuid: pending.attachmentUuid, }),
      envelopes: pending.envelopes,
    };
    state.messages[chosenIndex] = {
      ...chosen,
      result: {
        ...chosen.result,
        pollEventsFromAttachment: pollEvents,
      },
    };
```

### Rendered attachments and queue bookkeeping

An `attachment` record carries `rendered` and `renderedRole` when it reached the model
and carries neither when it did not
(`probes-of-the-server-environment-and-the-session-fork.md:376-380`).
The package returns only an attachment that carries `rendered`
(`package/claude-code-plugin/session-transcript/src/conversation-assistant-and-attachment-messages.ts:312`):

```ts
// package/claude-code-plugin/session-transcript/src/conversation-assistant-and-attachment-messages.ts:312
  if (record.rendered === undefined) return;
```

and reads its text from `rendered`,
whether a string or an array of entries carrying `content` or `text`
(`package/claude-code-plugin/session-transcript/src/conversation-message-state.ts:249-268`):

```ts
// package/claude-code-plugin/session-transcript/src/conversation-message-state.ts:261-268
function renderedTextOf(rendered: unknown,): string {
  if (isString(rendered,)) return rendered;
  /**
   Rendered text entries in order.
   */
  const texts = contentTextsOf(rendered,);
  return texts.join('\n',);
}
```

A `queued_command` attachment carries `attachment.origin` with `kind` `human`,
`peer` or `task-notification`,
`commandMode`,
and the rendered text
(`shapes-of-the-records-in-an-interactive-code-mode-session.txt:1384-1416`;
`probes-of-the-server-environment-and-the-session-fork.md:430-438`).
The shape record gives the human-origin form at lines 1387-1407 of
`doc/handover/claude-code-mcp-advisor-grilling-evidence/shapes-of-the-records-in-an-interactive-code-mode-session.txt`:

```text
# doc/handover/claude-code-mcp-advisor-grilling-evidence/shapes-of-the-records-in-an-interactive-code-mode-session.txt
 "attachment": {
  "type": "queued_command",
  "prompt": "<string of 126 characters>",
  "source_uuid": "<string of 36 characters>",
  "delivery_id": "<string of 36 characters>",
  "commandMode": "<string of 6 characters>",
  "origin": {
   "kind": "human"
  },
  "timestamp": "<string of 24 characters>",
  "humanTurn": true
 },
 "type": "attachment",
 "uuid": "<string of 36 characters>",
 "timestamp": "<string of 24 characters>",
 "rendered": [
  {
   "content": "<string of 445 characters>"
  }
 ],
 "renderedRole": "system",
```

A `queue-operation` record has `operation`,
`content` and bookkeeping only,
with no `origin`,
`rendered` or `renderedRole`.
The shape record gives the enqueue form at lines 1926-1932 of
`doc/handover/claude-code-mcp-advisor-grilling-evidence/shapes-of-the-records-in-an-interactive-code-mode-session.txt`:

```text
# doc/handover/claude-code-mcp-advisor-grilling-evidence/shapes-of-the-records-in-an-interactive-code-mode-session.txt
{
 "type": "queue-operation",
 "operation": "enqueue",
 "timestamp": "<string of 24 characters>",
 "sessionId": "<string of 36 characters>",
 "content": "<string of 96 characters>"
}
```

The package's backward scan keeps only assistant,
user,
attachment and system records as conversation records
(`package/claude-code-plugin/session-transcript/src/conversation-backward-scan.ts:24-29`):

```ts
// package/claude-code-plugin/session-transcript/src/conversation-backward-scan.ts:24-29
const CONVERSATION_RECORD_TYPES: ReadonlySet<string> = new Set([
  'assistant',
  'user',
  'attachment',
  'system',
],);
```

and the message build has cases only for assistant,
attachment and user records,
so no message comes from a `queue-operation` record
(`conversation-messages.ts:146-169`).
A rendered `queued_command` attachment becomes an attachment message whose `from` is its `origin.kind`
(`conversation-assistant-and-attachment-messages.ts:318-330`;
`conversation-assistant-and-attachment-messages.ts:349-356`;
`package/claude-code-plugin/session-transcript/src/conversation-message-state.ts:120-128`):

```ts
// package/claude-code-plugin/session-transcript/src/conversation-message-state.ts:120-128
function originKindOf(value: unknown,): string | typeof NO_ORIGIN_KIND {
  if (!isRecord(value,)) return NO_ORIGIN_KIND;
  /**
   Raw kind field of the origin object.
   */
  const { kind, } = value;
  if (isString(kind,) && (kind.length > 0)) return kind;
  return NO_ORIGIN_KIND;
}
```

### Reading from the end of a file

Real session files reach gigabytes;
one session folder measured on 2026-12-20 held files up to 6.7 GB,
and a reader that loaded a file whole ran out of a 4 GB heap
(`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md`
lines 537-561).
The package therefore reads a conversation backwards from the end of the file in bounded blocks,
not from the start
(`package/claude-code-plugin/session-transcript/src/read-complete-lines-from-end.ts:14-31`;
`package/claude-code-plugin/session-transcript/src/read-conversation-records-from-end.ts:126-185`;
see [the compaction record](claude-code-compaction-preserved-messages-are-off-the-parent-chain.md)).

## Verification

Version under test:
Claude Code 2.1.353 (`claude --version` on 2026-12-20),
installed at `~/.local/share/claude/versions/2.1.353`,
and `@monochromatic-dev/claude-code-plugin-session-transcript` 0.0.6
(`package/claude-code-plugin/session-transcript/package.json`).
The record evidence was read from real sessions of Claude Code on 2026-12-20;
no saved Claude Code session was opened in this run.

Harness:
build the package and compare the conversation layer with the first request after the latest compaction
and with the latest request of one session file:

```sh
# doc/troubleshooting/claude-code-code-mode-session-records-differ-from-what-reaches-the-model.md
pants --no-pantsd export-codegen //package/claude-code-plugin/session-transcript:build
node package/claude-code-plugin/session-transcript/dist/final/node/cli.mjs \
  --request first-after-latest-compaction /path/to/session.jsonl
node package/claude-code-plugin/session-transcript/dist/final/node/cli.mjs \
  --request latest /path/to/session.jsonl
```

The command prints a JSON report of counts and kinds only,
never session text
(`package/claude-code-plugin/session-transcript/src/cli.ts:28-42`).
The unit suite for the conversation layer and the check command:

```sh
# doc/troubleshooting/claude-code-code-mode-session-records-differ-from-what-reaches-the-model.md
pants --no-pantsd export-codegen //package/claude-code-plugin/session-transcript:test.unit
```

### Patterns that work cleanly

- The conversation layer omits a script's call and its result and reports `script-made-tool-call`.
  Unit test "leaves out a call made from a script and its result and reports the count" passes
  (`package/claude-code-plugin/session-transcript/src/read-conversation-context.unit.test.ts:784`).
- No message comes from a `queue-operation` record,
  and a `queued_command` attachment does.
  Unit test "takes no message from queue-operation records and delivers a queued_command attachment" passes
  (`read-conversation-context.unit.test.ts:905`).
- Only rendered attachments are returned with their role.
  Unit test "returns only rendered attachments with their role and takes instructions from rendered text" passes
  (`read-conversation-context.unit.test.ts:989`).
- A `poll_events` attachment joins the `Poll` result its parent link names.
  Unit test "attaches poll_events envelopes to the Poll result their parent link names" passes
  (`read-conversation-context.unit.test.ts:2051`).
- On the recorded session,
  at both requests after the compaction the comparison reported no missing or extra call,
  no script-made call and the same order
  (`doc/handover/claude-code-mcp-advisor-grilling-evidence/the-mended-parser-compared-with-the-request-log.txt:67-70`,
  `the-mended-parser-compared-with-the-request-log.txt:114-117`):

```json
# doc/handover/claude-code-mcp-advisor-grilling-evidence/the-mended-parser-compared-with-the-request-log.txt:67-70
   "inRequestMissingFromParser": 0,
   "inParserNotInRequest": 0,
   "parserCallsMadeByAScript": 0,
   "sameOrder": true
```

- Its tool result comparison marked no result different and found every sent context text
  (`the-mended-parser-compared-with-the-request-log.txt:80-81`,
  `the-mended-parser-compared-with-the-request-log.txt:98`,
  `the-mended-parser-compared-with-the-request-log.txt:127-128`,
  `the-mended-parser-compared-with-the-request-log.txt:145`,
  `the-mended-parser-compared-with-the-request-log.txt:147`).
- A `Poll` result whose record says no events is returned with the events beside it,
  or the events appear in a queued notice as a message
  (`probes-of-the-server-environment-and-the-session-fork.md:520-528`).

### Patterns that fail

- Taking the `Poll` result record text as what the model saw loses the request's event text
  (`probes-of-the-server-environment-and-the-session-fork.md:483-495`;
  `the-first-request-after-a-compaction-mapped-to-the-session-records.txt:15`).
- Returning every `assistant` `tool_use` block includes a script's calls,
  which the request never holds
  (`probes-of-the-server-environment-and-the-session-fork.md:478-481`;
  `the-first-request-after-a-compaction-mapped-to-the-session-records.txt:171`).
- Treating every attachment as sent includes `hook_success` and `poll_events` attachments that carry no `rendered`
  (`probes-of-the-server-environment-and-the-session-fork.md:376-380`).
- Turning `queue-operation` enqueue content into messages includes harness events and task notices,
  not the `queued_command` attachment that reached the model
  (`probes-of-the-server-environment-and-the-session-fork.md:430-438`).
- Attaching `poll_events` directly as its own message instead of joining it to the `Poll` result
  leaves the result text different from the request
  (`how-poll-events-reach-the-model-in-an-interactive-session.txt:11-17`;
  `the-first-request-after-a-compaction-mapped-to-the-session-records.txt:15`).

## Verified workarounds

The package's conversation layer is the workaround:

- `buildConversationMessages` collects `madeBy: other` call identifiers,
  skips those assistant records
  and their results,
  and reports the skip `script-made-tool-call`
  (`package/claude-code-plugin/session-transcript/src/conversation-messages.ts:73-97`,
  `conversation-messages.ts:146-154`,
  `conversation-messages.ts:171-178`;
  `package/claude-code-plugin/session-transcript/src/conversation-user-messages.ts:242-248`).
- `appendAttachmentRecord` returns messages only for attachments that carry `rendered`
  and reads their text from `rendered`
  (`package/claude-code-plugin/session-transcript/src/conversation-assistant-and-attachment-messages.ts:257-313`;
  `package/claude-code-plugin/session-transcript/src/conversation-message-state.ts:249-268`).
- A `poll_events` attachment without `pollCall` is joined to the `Poll` call by its result record's identifier
  (`conversation-assistant-and-attachment-messages.ts:289-311`;
  `conversation-assistant-and-attachment-messages.ts:374-432`).
- `queue-operation` records are dropped as non-conversation kinds and counted in `nonConversationKindCounts`
  (`package/claude-code-plugin/session-transcript/src/conversation-backward-scan.ts:24-29`;
  `package/claude-code-plugin/session-transcript/src/read-conversation-records-from-end.ts:168-183`).
- A rendered `queued_command` attachment becomes an attachment message with `from` from `origin.kind`
  and its `renderedRole`
  (`conversation-assistant-and-attachment-messages.ts:318-356`;
  `package/claude-code-plugin/session-transcript/src/conversation-message-state.ts:108-128`).
- A saved result file under `tool-results` is read only for a result whose call is in the message context;
  a script's saved result is omitted with the script's call
  (`package/claude-code-plugin/session-transcript/src/conversation-tool-results.ts:1-10`;
  `conversation-user-messages.ts:242-248`;
  `probes-of-the-server-environment-and-the-session-fork.md:497-498`).

Tradeoffs:

- Script calls and their results are left out entirely;
  a caller sees only the skip counts,
  not the script's inner calls.
- An attachment without `rendered` is left out with no skip entry;
  a release that omits `rendered` on an attachment that did reach the model would silently lose it.
- A `poll_events` attachment with `pollCall` is not joined and is left out when it has no `rendered`.
- How several `poll_events` attachments or several non-`Poll` calls share one result record is open;
  the layer picks a call named `Poll`,
  or the only call from that result record.
- `queue-operation` records are exposed only as counts in `nonConversationKindCounts`,
  not as messages.
- The reader is a reconstruction from recorded shapes;
  a future Claude Code release that changes a field
  or adds a maker value needs a new probe.

## What does not work

- Reading the `Poll` result record text as the model's input loses the event text
  (`probes-of-the-server-environment-and-the-session-fork.md:483-495`).
- Treating every `assistant` `tool_use` block as a model call includes script calls
  (`probes-of-the-server-environment-and-the-session-fork.md:478-481`).
- Treating every attachment as sent includes `hook_success` attachments and unrendered `poll_events`
  (`probes-of-the-server-environment-and-the-session-fork.md:376-380`).
- Reading `queue-operation` content as the owner's messages mixes harness events and task notices
  with the queued commands that were sent
  (`probes-of-the-server-environment-and-the-session-fork.md:430-438`).
- Reading the session file whole for a live conversation ran out of a 4 GB heap on a real folder
  (`probes-of-the-server-environment-and-the-session-fork.md:539-542`).

## Upstream filing decision

Exempt:
`.out-of-scope/claude-code-upstream-bugs.md` says this project does not file or track Claude Code bugs upstream.
Walking the checks anyway:

1.  Upstream's fault:
    the record format is Claude Code's own internal bookkeeping,
    and the request log shows what actually reached the model.
    A reader that assumes every record is a model message is not an upstream defect.
2.  Upstream could document the record semantics,
    but no fix is required for the product to work.
3.  No documentation covers this use case.
4.  Not checked,
    because the exemption applies.
5.  The exemption records that Claude Code issue reports go unanswered.
6.  No prototype is possible against the compiled binary without patching it.

Nothing to file.

## What the package leaves open

- Whether every attachment type reaches the model as rendered text;
  the layer returns only attachment records that carry `rendered`.
- The shape of `rendered` for attachment types other than `instructions`;
  the layer reads a string or array entries carrying `content` or `text`.
- Whether a `poll_events` attachment with `pollCall` also reaches the model directly;
  the layer does not join it and leaves it out when it has no `rendered`.
- How several `poll_events` attachments or several non-`Poll` calls share one result record.
- Which `origin` kinds exist beyond `human`,
  `peer` and `task-notification`;
  the layer keeps the raw `origin.kind` string.
- Whether an `isMeta: true` user record is owner text;
  the layer keeps its record-derived `from` and `isMeta`.
- How several scripts running at once or duplicate tool-call identifiers are ordered;
  the first record wins when an identifier repeats.
- Which record ends a conversation when none is named and the file ends with a record that carries no uuid.
- One session was compared,
  with one compaction
  (`probes-of-the-server-environment-and-the-session-fork.md:532-533`).
