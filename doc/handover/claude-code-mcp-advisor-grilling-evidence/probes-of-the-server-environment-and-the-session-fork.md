# Probes of what Claude Code gives a stdio MCP server and of forking the calling session

> Moved 2026-12-20 by the advisor package move into `package/advisor`
> (`doc/planning/claude-code-mcp-advisor.md`);
> paths and names below this note are historical:
> `package/agent-harness-shared/advisor` is now `package/advisor/core`;
> `@monochromatic-dev/agent-harness-shared-advisor` is now `@monochromatic-dev/advisor-core`;
> `package/pi-plugin/advisor` is now `package/advisor/pi-plugin`;
> `@monochromatic-dev/pi-plugin-advisor` is now `@monochromatic-dev/advisor-pi-plugin`;
> `package/dsh-plugin/advisor` is now `package/advisor/dsh-plugin`;
> `@monochromatic-dev/dsh-plugin-advisor` is now `@monochromatic-dev/advisor-dsh-plugin`.

These records back the facts in [the interview record](../claude-code-mcp-advisor-grilling.md).
Each probe registered a throwaway stdio MCP server with one tool,
started a headless Claude Code session in an empty scratch folder,
and had that session call the tool.
Inside the tool call the server recorded what it was given,
then started `claude -p` itself against the session that was calling it.
The server sources are `probe-one-server-source.txt` and `probe-two-server-source.txt` in this folder.
Session ids,
tool-use ids,
socket paths and tokens are left out of this record.

Who ran them:
the Claude Code session that held the interview (Fable 5.2).
Who checked them:
no one yet.

## Probe one, a Haiku session forked with Haiku, 2026-12-20T08:52:40-05:00

Claude Code version:
`2.1.353` (`claude --version`).

The outer command,
run with every `CLAUDE` variable of the starting shell unset first:

```bash
# doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md
claude --print --model haiku --mcp-config probe-mcp.json --strict-mcp-config \
  --allowedTools mcp__probe__probe --output-format json --max-budget-usd 1 \
  'The secret word is PLOVER-7. Call the probe tool exactly once, then repeat its result text verbatim.'
```

The command the server ran inside the tool call:

```bash
# doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md
claude --print --resume "${CLAUDE_CODE_SESSION_ID}" --fork-session --no-session-persistence \
  --safe-mode --strict-mcp-config --tools '' --model haiku --output-format json \
  'Advisor probe. Use no tools. In plain text: (1) quote the first user message verbatim; ...'
```

What it showed:

- The server's environment held `CLAUDE_CODE_SESSION_ID`,
  and its value equalled the `session_id` the outer run printed.
  It also held `CLAUDE_PROJECT_DIR` and `CLAUDECODE`.
- The `tools/call` request carried `_meta` with `claudecode/toolUseId` and `progressToken`.
- The `initialize` request named the client `claude-code` with protocol version `2025-11-25`.
- The session file existed under the user's Claude Code projects folder,
  named after the session id.
- When the call started,
  the last record in that file was a `call-started` record naming this tool call.
  The `assistant` record holding the tool call sat later in the finished file.
- The fork exited with status zero after 3.6 s,
  quoted the first user message word for word,
  named the probe call as the last tool call,
  and described it as interrupted with no result.
- After the run the projects folder held only the calling session's file,
  so `--no-session-persistence` kept the fork off disk.
- The fork read 1,559 cached input tokens and wrote 7,390,
  so it did not reuse the calling session's prompt cache.
- The outer model reached the tool through `ToolSearch` first.

## Probe two, a Sonnet session forked with Opus, 2026-12-20T08:59:03-05:00

The scratch folder held a `CLAUDE.md` with one line,
`Project rule: the mascot is a heron named QUILL-9.`
The outer command was probe one's with `--model sonnet` and this prompt:

```text
# doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md
First, in your reply text, write one sentence containing the code word ZEBRA-3.
Then, in that same reply, call the probe tool exactly once.
After its result arrives, repeat the result text verbatim and stop.
```

Inside the tool call the server first read the session file at intervals,
looking for the `assistant` record that holds this tool call,
then ran two forks with `--model opus` one after the other:
one with `--safe-mode`,
one with `--settings '{"disableAllHooks":true}' --disable-slash-commands` in its place.

What it showed:

- One millisecond after the call started,
  the session file had no `assistant` record for the call.
  Fifty-one milliseconds after,
  it had one.
- Both forks exited with status zero and answered as `claude-opus-5-5`,
  the safe-mode one after 8.4 s and the other after 7.3 s.
- Both quoted the sentence the Sonnet session wrote before its tool calls.
- Both quoted the `CLAUDE.md` rule.
  The safe-mode fork added that a newer system message said the file was no longer present.
- Both described the probe call as interrupted with no result.

## The interactive session, 2026-12-20T08:57:09-05:00

The interview ran in an interactive Claude Code session,
with stdio MCP servers registered at user scope.
For each child of that session's process,
`/proc/<pid>/environ` held `CLAUDE_CODE_SESSION_ID` equal to the session's own id.

## Probe three, a fresh Opus run reading the serialized conversation, 2026-12-20T09:07:55-05:00

A `jq` program wrote probe two's session as text,
one line for each text block,
tool call and tool result,
under the heading `## Serialized conversation`,
followed by a focus question.
A fresh run in an empty folder read that text on standard input:

```bash
# doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md
claude --print --model opus --system-prompt "$(cat advisor-system-prompt.txt)" --tools '' \
  --safe-mode --strict-mcp-config --no-session-persistence --output-format json \
  --max-budget-usd 2 < serialized.txt
```

The system prompt was `ADVISOR_SYSTEM_PROMPT` from `package/agent-harness-shared/advisor/src/constants.ts`.
The focus question asked who the reader is in relation to the agent,
what the agent's last action was,
and whether it missed anything.

What it showed:

- The run exited with status zero after 13.5 s and answered as `claude-opus-5-5`.
- Its reply opened
  "I'm the Advisor,
  an independent reviewer for the primary agent.
  I don't do its task."
- It named the agent's last action correctly and listed what the agent did against its instructions.
- It mentioned the name of the folder it ran in,
  which the serialized text did not contain.

The same chain then asked Claude Code to export probe two's session:

```bash
# doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md
claude --print --resume "${SESSION_ID}" --fork-session --no-session-persistence --safe-mode \
  --strict-mcp-config --output-format json '/export export.txt'
```

- The run answered "/export isn't available in this environment."
  and wrote no file.

## Probe four, the whole path from inside a live session, 2026-12-20T09:43:23-05:00

The probe server offered a tool named `advisor` with `"anthropic/alwaysLoad": true` in its `_meta`.
On a call it waited for the `assistant` record holding the call,
wrote the session as text with probe three's `jq` program,
and started the reviewer itself,
with its own environment handed on:

```bash
# doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md
claude --print --system-prompt "$(cat advisor-system-prompt.txt)" --tools '' --safe-mode \
  --strict-mcp-config --no-session-persistence --output-format json \
  --model fable --fallback-model opus < serialized.txt
```

The calling session was `claude --print --model sonnet`,
asked to consult the advisor before choosing between two ways to delete old files.

The first run,
with the owner's settings as they are:

- The session answered "The advisor agreed with `find`" after one turn,
  and the probe server recorded no call.
  The built-in advisor had answered.

The second run,
with `CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1` in the calling session's environment and in the reviewer's:

- The session's first record was a call to `mcp__advisor__advisor` with a `question`,
  with no `ToolSearch` before it.
- The reviewer exited with status zero after 37 s and answered as `claude-fable-5-2`.
- Its reply opened
  "**Verdict:**
  commit to the single `find … -delete`;
  your plan is sound,
  with three fixes to make first."
- The calling session then wrote "I added `-H`",
  and "I left out the suggested `-xdev` (stay on one filesystem) and the rejection of `/`,
  to keep the change small".
- A small run with the server's environment handed on got a session id different from the caller's,
  and the same run with every `CLAUDE` variable removed answered the same.

Two runs from a shell:

- `--model claude-nonexistent-model-9 --fallback-model haiku` was answered by `claude-haiku-5-5`,
  named under `modelUsage`,
  with a line tagged `claude-code:unrecognized_model` on standard error.
  Standard error also said "Advisor disabled",
  which is how the probe learned that a reviewer run has the built-in advisor attached.
- Nine megabytes of filler text on standard input for `--model haiku` came back after 466 ms:
  `result` "Prompt is too long",
  `is_error` true,
  `terminal_reason` `blocking_limit`,
  cost zero,
  exit status 1.

The server's record of the second run,
with the text the reviewer was given and both answers whole,
is `probe-four-what-the-server-recorded.txt` in this folder.

## The long conversation, 2026-12-20T09:41:58-05:00

The interview's own session file,
written as text by probe three's `jq` program,
was read by a Fable reviewer at effort `xhigh` from an empty folder.
The command,
the fields of its JSON result and the reviewer's whole answer are in
`long-conversation-review-by-fable-result.txt` in this folder.

- The run took 5 min 22 s,
  4 min 58 s of it before the first word.
- It read 347,991 input tokens and wrote 29,945,
  of which 27,206 were thinking.
- Claude Code priced it at 6.77 USD at list price.
- The answer described the reviewer's own prompt and the losses of the `jq` program;
  the interview record lists them under "What that reviewer reported from its own seat".

## Probe five, a headless session and a server on the repository's MCP library, 2026-12-20T10:37:40-05:00

Every earlier probe used a hand-written server that answers `initialize`.
The advisor server will sit on `@monochromatic-dev/mcp-stdio`,
which answers `server/discover` and refuses `initialize`.
A headless session in an empty folder was given only the built `search-fetch` server,
which sits on that library:

```bash
# doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md
claude --print --model haiku --mcp-config headless-mcp.json --strict-mcp-config --output-format json \
  'List the exact names of every tool you have whose name starts with mcp__, one per line. ...'
```

- The session answered `mcp__search-fetch__web_fetch` and `mcp__search-fetch__web_search`,
  and said both were deferred until a tool search.
- So a headless session connects to a server on that library today.
  The record `doc/troubleshooting/claude-code-mcp-protocol-negotiation.md` says such a connection has also failed,
  on a day when a remote switch was off.

## Probe six, a call made from a script in an interactive Code Mode session, 2026-12-20T11:01:14-05:00

`spawn-claude` refused with "Could not find calling Claude session",
because the interviewing session had no record under the spawn plugin's `.by-pid` folder.
The session was started instead with a pseudo-terminal,
as its own user unit,
in the repository's folder:

```bash
# doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md
script --quiet --flush --command \
  "claude --model sonnet --mcp-config probe-mcp-4.json --allowedTools mcp__probe__probe -- '<prompt>'" \
  typescript.txt
```

A first start put the prompt after `--allowedTools` with no `--`,
and Claude Code read the prompt as a tool name and stopped.

The prompt asked for one call to `mcp__probe__probe`,
"the way you normally call MCP tools in this session".
The probe server read the session file five times while the call ran and four times after it had answered.
Its source is `probe-six-server-source.txt` in this folder.

- The server's environment held `CLAUDE_CODE_ENTRYPOINT` `cli` and `CLAUDE_CODE_EXPERIMENTAL_CODE_MODE` `1`.
- The request's `_meta` held a `claudecode/toolUseId` that starts `repl_`,
  and a `progressToken`.
- While the call ran,
  from 11 ms to 2.5 s,
  no record in the session file held that id.
- Half a second after the server answered,
  two records held it:
  an `assistant` record marked `madeBy` `other`,
  and a `user` record.
- While the call ran,
  the newest `call-started` record named the script tool,
  `REPL`,
  with an id that starts `toolu_` and a `lastRowUuid`,
  and that id was already held by an `assistant` record marked `madeBy` `model` and by a `user` record,
  11 ms into the call.

So a server called from a script cannot find its own call in the file while it runs,
but the script's call,
with the model's message that holds the script,
is in the file from the start.

## Probe seven, the session id after `/clear`, 2026-12-20T12:27:13-05:00

An interactive Haiku session in the repository's folder was driven through a pseudo-terminal by a script,
as its own user unit:
one prompt that asks for one call to `mcp__probe__probe`,
then `/clear`,
then the same prompt again.
The probe server's source is `probe-seven-server-source.txt` and what it recorded is
`probe-seven-what-the-server-recorded.txt`,
both in this folder.
A first run recorded nothing:
the server read every recently changed session file of every project and stopped on one of the large ones;
the second run read only small files of the session's own project folder.

- `/clear` does not start the server again.
  Both calls reached one server process,
  so its environment is the one it was started with.
- After `/clear` the id in the server's environment names the conversation that was cleared.
  The first call's id was in the file that id names.
  The second call's id was in another file,
  and the file the environment names did not change after `/clear`.
- The file written after `/clear` names the old one.
  It holds a `derived-from` record whose `sessions` list holds the old id,
  and its `assistant`,
  `user` and `attachment` records carry two ids:
  `sessionId` is the new file's own name,
  and `session_id` is the old id,
  the one the server's environment holds.
  The old file names the new one nowhere.

So the id in the environment says which process the caller is,
not which conversation.
A server finds the conversation among the session files of the project folder:
the file that id names,
or a file whose `derived-from` record or whose records' `session_id` name that id,
and of those the one written last.

Probe eight measured a second `/clear`.
Not probed:
a resume inside one process.

## Probe eight, the session id after a second `/clear`, 2026-12-20T12:46:47-05:00

The session of probe seven was driven again with two clears:
a call,
`/clear`,
a call,
`/clear`,
a call,
all reaching one server process.
The server's source is `probe-eight-server-source.txt`,
and what it recorded is `probe-eight-what-the-server-recorded.txt`,
both in this folder.

- Each call landed in a file of its own,
  and after each `/clear` the file the environment's id names stayed as it was.
- A `derived-from` record names only the conversation just cleared.
  The file written after the second `/clear` has one such record listing one session,
  and that session is not the one the environment names.
- In all three files the `assistant`,
  `user` and `attachment` records carry the environment's id as `session_id`,
  and no other value.

So `session_id` on the records is what ties a session file to the calling process,
however often the conversation was cleared;
the `derived-from` record ties a file only to the one before it.
A resume inside one process is still not probed:
driving the session picker could open one of the owner's real sessions and write into it.

## The record shapes of an interactive Code Mode session, 2026-12-20T12:03:12-05:00

The parser's first two layers were written from headless probe sessions.
Run on the interview's own session file,
an interactive Code Mode session,
the conversation layer returned in 155 ms and held the owner's mid-turn messages and question answers,
and it showed three things the headless shapes had not:

- Record kinds the headless sessions never wrote:
  `mode`,
  `permission-mode`,
  `repl-mode`,
  `ai-title`,
  `file-history-snapshot` and `file-history-delta`.
  The parser warned once for every such record.
- An `attachment` record carries `rendered` and `renderedRole` when it reached the model,
  and carries neither when it did not.
  The `hook_success` and `poll_events` attachments,
  the most frequent ones,
  carry neither.
- One `user` record in the whole session has `origin` with `kind` `human`.
  Everything else the owner sent arrived in the middle of a turn or as the answer to a question,
  and the conversation layer labelled 285 messages as the owner's.

`shapes-of-the-records-in-an-interactive-code-mode-session.txt` in this folder holds one example of each
record shape that session file contains,
with its count,
its keys and its nesting,
and with every string value replaced by its length.
It holds no text of the conversation.

## What a compaction leaves in an interactive session file, 2026-12-20T12:06:18-05:00

The interview's session was compacted once by the harness while this work ran.
`linkage-of-the-records-around-a-compaction-in-an-interactive-session.txt` in this folder maps the records
around that compaction by line number,
kind and what each parent link names,
with no text of the conversation.
What it shows:

- The `system` record with subtype `compact_boundary` has a null `parentUuid`,
  and its `logicalParentUuid` names the last record written before the compaction.
- Its `compactMetadata` names the messages the worker keeps verbatim:
  `preservedSegment` holds `headUuid`,
  `tailUuid` and `anchorUuid`,
  and `preservedMessages` holds the list `uuids`.
  The anchor is the summary record.
  The list held 527 ids,
  every one a record of the file between the head and the tail,
  and it is not in line order.
- A walk of `parentUuid` from the newest record ends at the boundary and visits none of those 527 records.
  The conversation layer returned 46 messages for that session:
  the summary and what followed it,
  without the kept messages the worker still sees.
- The records between the head and the tail that the list leaves out are the tool calls a script made
  (`assistant` records with `madeBy` `other`) and their results,
  91 of each.
  The harness's own list of what stays in the worker's context leaves a script's calls out.
- The summary is a `user` record with `isCompactSummary` and `isVisibleInTranscriptOnly` both true.
  What the second flag means for the request is not known.
- Between the boundary and the summary the chain holds attachments written again for the new context:
  `compact_file_reference`,
  `instructions`,
  `session_context` and `date`.
  After the summary come `task_status`,
  `invoked_skills` and the listings a session starts with.
- Where the kept messages sit among the attachments that follow the summary is not settled by the file.
  The anchor naming the summary supports placing them right after it.

The same session shows what the queue records are.
Of its `queue-operation` records with content,
one enqueue is text the owner typed and one is a message from another session;
the others are harness events and task notices.
What reached the model from the queue is the `attachment` of type `queued_command`,
which is in the parent chain and carries `origin` with a `kind`
(`human`,
`task-notification` or `peer`),
`commandMode` and the rendered text.

## What the session's own request log shows, 2026-12-20T12:13:55-05:00

A session file logs each request to the model:
an `api-request` record names how many earlier messages it keeps (`keep`) and the hashes of the ones it adds (`tail`),
and an `api-request-blob` record holds one message under its hash.
Replaying `keep` and `tail` in file order gives each request's message list.

- The log is not complete.
  Of 533 hashes the interview session's requests name,
  64 have no blob record in the file,
  each the user message of its request's tail;
  239 of 248 replayed requests hold at least one.
  So the log cannot be the parser's source.
- The first request after the compaction starts a new thread,
  keeps nothing,
  and every one of its 158 messages has its blob.
  It is the measured answer to what the worker's context holds after a compaction.
  `the-first-request-after-a-compaction-mapped-to-the-session-records.txt` in this folder maps each of its blocks
  to the session record that holds the same tool-call id or the same text,
  by line number and kind.

What that request holds,
in order:

1.  One `user` message:
    the file references and the project instructions written again for the new context,
    the session context,
    and last the compaction summary.
    The summary is sent,
    whatever `isVisibleInTranscriptOnly` means.
2.  The kept records the boundary's `preservedMessages` list names,
    in rising line order,
    grouped into `assistant` and `user` messages.
    Between them sit messages with the role `system`,
    21 in that request,
    which are the attachments rendered as `system`.
3.  One `system` message with the listings the chain holds after the summary.

No block of that request is a tool call a script made:
every `tool_use` block names an `assistant` record with `madeBy` `model`.
A script's calls and their results never reach the model,
which sees the script's own result instead.

A `Poll` result is not always the text its record holds.
For 70 `Poll` results the record says there were no events;
the request sent some of them with event text,
thousands of characters long.
That text is in an `attachment` of type `poll_events` with no `pollCall` field and `endsRequest` true,
whose `parentUuid` names the `Poll` result;
its `envelopes` hold the events.
The session has 41 such attachments,
and 39 of them name a `Poll` result that says no events.
`how-poll-events-reach-the-model-in-an-interactive-session.txt` in this folder shows three such places,
record by record.
In Code Mode a script's result reaches the model this way,
so a reader that takes only the record's text loses it.

This session holds no tool result of a call the model made whose text was saved under `tool-results`:
the two records with `toolUseResult.persistedOutputPath` are results of calls a script made.

## The mended parser against the request log, 2026-12-20T12:39:36-05:00

After its mend the conversation layer was run on the interview's session file and compared with the request log,
at three requests whose every message has its blob:
an early one,
the first after the compaction,
and the latest.
`the-mended-parser-compared-with-the-request-log.txt` in this folder holds the counts.

- At both requests after the compaction the layer returns every tool call of the request,
  in the request's order,
  and none a script made;
  every thinking block and every text of the model;
  every text sent in the user or system role,
  equal or as parts of it;
  and no text the request does not hold.
  It names no message the owner's there,
  and the context of those requests holds no record that says a human wrote it.
- At the early request it names one message the owner's,
  and that context holds one such record.
- A `Poll` result whose record says no events is returned with the events beside it:
  the request's text for it is,
  line for line,
  in an event the layer attaches to the result or in a queued notice it returns as a message.
- One call of the early request has no record in the file:
  a `Poll` call the harness added to the model's reply,
  whose id starts `poll_`.
  The layer cannot return a call with no record;
  it returns that call's events on the result of the script call they belong to.

So the layer returns what the model was sent,
with events that arrived outside a recorded `Poll` call packaged on another result.
One session was compared,
with one compaction.
The comparison is a script in the session's scratch,
not yet a command of the package.

## The sizes of real session files, and what reading them whole costs, 2026-12-20T13:04:30-05:00

The finder of the calling conversation passed its tests on session folders built by hand.
Run against the session folder of this repository on the owner's machine,
with the id of the interview's live session,
it ran out of memory on a 4 GB heap after 24 seconds and found nothing.

- That folder held 170 session files,
  17,927,777,321 bytes together;
  the largest was 6,748,290,863 bytes.
- The interview's own session file was 29,817,118 bytes.
- Two of the 170 files had changed in the two minutes before the count.
- A program that only splits the largest file into lines read it in 9.9 s.
- In the largest file,
  records of the conversation itself
  (`assistant`,
  `user` and `attachment` records,
  whose first key is `parentUuid`)
  were about two thirds of the bytes and numbered about 760,000;
  `api-request-blob` records were a tenth of the bytes,
  `data-flow-records` nine in a hundred and `api-request` four in a hundred.

So neither choosing among session files nor reading one conversation may read a file whole:
what the worker's context holds is at the end of its file,
and a file not written in the moments before a call is not the caller's.
The serialized text of the interview's own conversation,
read after its compaction,
was 736 items and 1,691,617 characters,
the largest item 103,388 characters;
reading took 269 ms and writing the text 5 ms.

## The conversation layer reading from the end of real files, 2026-12-20T13:22:11-05:00

After the change that makes the conversation layer read from the end of a file,
`readConversationContext` was run for the newest record of the five largest session files of this repository's folder,
and of the interview's own,
in one process capped at 6 GB:

- 6,748,290,863 bytes:
  123 ms,
  21,492,824 bytes read from the end,
  556 messages.
- 3,728,214,852 bytes:
  50 ms,
  229,501 bytes read,
  32 messages.
- 3,027,872,612 bytes:
  54 ms,
  9,810,550 bytes read,
  437 messages.
- 1,621,913,563 bytes:
  52 ms,
  12,446,126 bytes read,
  250 messages.
- 349,166,628 bytes:
  1 ms,
  125,757 bytes read,
  13 messages.
- 33,723,284 bytes,
  the interview's own:
  114 ms,
  19,058,642 bytes read,
  839 messages.

The process held 272 MB when the last had been read.
Every one of the six had been compacted,
so none needed reading back to its start.
The package's own command,
`session-transcript-check-against-request-log`,
then reported agreement for the interview's session at an early request,
at the first after its compaction and at the latest.
That command had first reported every `Poll` result with events as different:
the lines it could not find were the opening tags of events,
whose `nonce` attribute is stamped at each delivery and kept by no record.
It now compares events without that attribute
(`git log --grep="compares events without their delivery nonce"` finds the commit).

## The finder on the real session folder after its mend, 2026-12-20T13:23:56-05:00

The finder now looks at each file's metadata,
opens only files changed in the two minutes before the call or named by the environment's id,
and reads their ends.
Run from the interview's live session against this repository's session folder,
170 files and 17,941,732,306 bytes:

- For the newest call the model had made,
  given by that call's own id,
  it answered in 14 ms:
  the interview's session file,
  found by the call's record,
  ending at the record that holds the call.
- For an id that starts `repl_` and that no record holds,
  as a script's call has,
  it answered in 11 ms:
  the same file,
  found by the newest started call,
  ending at the model's record that holds the running script.

The process held about 150 MB.
Before the mend the same run ended out of memory after 24 seconds.

## How the forks of probes one and two spoke

Read again on 2026-12-20 after the owner rejected forking:

- Probe one's fork closed with
  "I have no tool results to report for the probe,
  so I can't give you its output."
- Probe two's safe-mode fork closed with
  "That means I couldn't repeat the probe result word for word as the original task asked."
- Probe two's other fork wrote "The only sentence I wrote was" about the calling session's text.

Each fork took the calling session's task and words for its own.

## What these probes did not cover

- A long session,
  one near the reviewer's context limit,
  or one that Claude Code has compacted.
- A calling session on Fable,
  and a Fable reviewer.
- Whether the id in the server's environment still names the conversation after a resume inside one process.
  Probes seven and eight measured `/clear`,
  once and twice.
- A subagent that calls the tool.
- A calling session started with `--no-session-persistence`.
- More than one run of each probe.
