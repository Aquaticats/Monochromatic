# Planning: a Claude Code MCP advisor tool

Unapproved and not final.
Written 2026-12-20 by a Pi run from the design interview record
[`doc/handover/claude-code-mcp-advisor-grilling.md`](../handover/claude-code-mcp-advisor-grilling.md) and its
[probe record][probe-record],
then revised 2026-12-20T09:56:34-05:00 for the sixth interview round,
probe four and the other facts the record now holds,
and revised 2026-12-20T10:29:01-05:00 to answer the independent review of Qwen 4 Max,
and revised 2026-12-20T12:20:40-05:00 to take in the reviewer-run and calling-session probes
(`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md`
and `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md`),
the interactive session records in
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md`,
and the landed work recorded in `doc/handover/claude-code-mcp-advisor-grilling.md`,
"Work underway".
Status:
this is a proposal,
whose design the owner confirmed on 2026-12-20 and whose work the owner authorized to start
(record fact,
`doc/handover/claude-code-mcp-advisor-grilling.md`,
Q33,
Q34 and Q38).

The owner's request,
quoted from the interview record:

> Make mcp advisor tool that works in Claude Code with claude -p

The owner's clarification,
quoted the same way:

> No,
> I'm not saying the mcp server is under claude -p.
> I'm saying the mcp server probably should invoke claude -p in of itself.

## How sources are marked

Every design decision below carries one source label:

- `(settled, Qn)`:
  a decision from the interview record's "Settled decisions",
  with its question number.
- `(accepted)`:
  a dependency from "Dependencies the owner accepted".
- `(adopted)`:
  an item from "Adopted without asking".
- `(proposal, record)`:
  an item of the interview record's "Proposals of the session that the owner has not decided".
- `(proposal)`:
  an implementation proposal in this document that is not an owner decision.
- `(measurement pending)`:
  an item the record puts under "Decided by measurement,
  not yet measured".
- `(record decision)`:
  an owner decision quoted in a cited precedent record,
  named where it is used.
- `(record fact)`:
  a measured fact the interview record or the probe record states,
  or a source read named in place.

No decision is labelled from the removed section:
the record has no such section now,
and every item that was in it was put to the owner as Q20 to Q26.

## Status and what is not authorized

This page is a planning document under `doc/planning/`.
No package is moved,
no product code is written,
no settings file is changed,
and no Claude Code configuration is edited by this page or by the run that wrote it.
The independent review Q17 asked for ran on Qwen 4 Max
([the review](claude-code-mcp-advisor-independent-review.md));
the interviewing session weighed its findings in the interview record,
and this revision answers each finding under "Review findings and how this revision answers them".
The owner confirmed this design on 2026-12-20,
answering "Confirmed (Recommended)" to both halves of a ten-point statement of it
(Q33 and Q34 in the interview record),
and answered "Start now,
in that order (Recommended)" to when the work starts (Q38).
The work follows "Order of work";
the first sentences of this section describe the runs that wrote this page,
not what is authorized now.
After this page was written the owner also settled the folder the reviewer runs in,
the caller's project folder (Q35),
that nothing bridges the time after 2027-01-05 (Q37),
and that every proposal this page labels as the record's stands (Q39 and Q40).
No one has checked the review.

Rule `EPR` was tightened on 2026-12-20 with the text the owner accepted as Q19;
the owner's answer to Q18 was "Prefer tightening existing rules.",
and the tightened text stands in `AGENTS.md`;
this document applies it under "Precedent from the Pi advisor weighed under EPR".

## What gets built

The work creates a `package/advisor` family (settled,
Q15,
"Whole family now"),
following the product-category decision in
[`doc/planning/generic-category-elimination.md`](generic-category-elimination.md),
"Product versus host":
pieces of one product that share code belong to one product category.
Package names follow their folder paths under rule `SGD`.

New packages:

- `package/advisor/claude-code-mcp`,
  name `@monochromatic-dev/advisor-claude-code-mcp`.
  This is the stdio MCP server that exposes the `advisor` tool to Claude Code
  (settled,
  Q15).
- `package/advisor/reviewer-prompt`,
  name `@monochromatic-dev/advisor-reviewer-prompt`.
  Holds the reviewer system prompt split out of the advisor core (settled,
  Q15;
  split reason settled,
  Q2);
  the guidance text written for Pi belongs to the Pi adapter and moves there (proposal),
  and the Claude Code tool description and MCP instructions are their own text (proposal,
  answering review finding 14).
- `package/advisor/evidence-size`,
  name `@monochromatic-dev/advisor-evidence-size`.
  Holds the unchanged evidence-size functions split out of the advisor core
  (settled,
  Q15;
  its relation to Q26 and the Pi core's unchanged behaviour are under
  "When the text is too large").
- `package/claude-code-plugin/session-transcript`,
  name `@monochromatic-dev/claude-code-plugin-session-transcript`.
  This is the parser of Claude Code session files (settled,
  Q16,
  "package/claude-code-plugin (Recommended)").

Moved packages (settled,
Q15;
ledger under "The move of the advisor packages"):

- `package/agent-harness-shared/advisor` becomes `package/advisor/core`,
  name `@monochromatic-dev/advisor-core`.
- `package/pi-plugin/advisor` becomes `package/advisor/pi-plugin`,
  name `@monochromatic-dev/advisor-pi-plugin`.
- `package/dsh-plugin/advisor` becomes `package/advisor/dsh-plugin`,
  name `@monochromatic-dev/advisor-dsh-plugin`.

Only one MCP server is new.
The Pi adapter,
the DSH adapter and the MCP server are three host surfaces over the advisor core,
as `package/search-fetch` has its core,
CLI,
Pi adapter,
DSH adapter and MCP server
(proposal,
following [`doc/planning/search-fetch-cli.md`](search-fetch-cli.md)).
Workspace packages import each other through the `/ts` subpath
([`doc/decision/workspace-ts-source-imports.md`](../decision/workspace-ts-source-imports.md)).

The server is built on `@monochromatic-dev/mcp-stdio`
(accepted),
in the shape of `package/mcp/mvm` and `package/search-fetch/mcp`.
Its tool input schema is written in `valibot` (accepted),
which `@monochromatic-dev/mcp-stdio` turns into JSON Schema.
Logging,
caught values and thrown errors use `@monochromatic-dev/logger-core`,
`@monochromatic-dev/caught-value-core` and `@monochromatic-dev/or-throw-core` (accepted).
The reviewer is started with `node:child_process` (accepted),
as `package/search-fetch/core/src/gh-process.ts` starts `gh`.
The build and tests follow `package/search-fetch/mcp` (accepted):
`@monochromatic-dev/config-rolldown`,
`@monochromatic-dev/config-typescript`,
`@monochromatic-dev/test-harness-core`,
and a Pants `BUILD` file with the same targets.
Not used (accepted):
`@monochromatic-dev/agent-harness-shared-session-discovery`
and any Claude Code hook.

## The tool contract

The server's proposed name is `advisor`,
so the tool is `mcp__advisor__advisor`,
and the tool asks to be loaded upfront (proposal,
record).
The server config would carry that name in `createMcpServer` (proposal).
A package `bin` name is needed for the registration command;
`advisor-mcp` is a proposal,
matching `search-fetch-mcp`.

The tool takes one optional `question` string (settled,
Q24,
"An optional question (Recommended)").
The reviewer's model is not a tool parameter:
it is a setting only
(settled,
Q8,
"Setting only,
default fable (Recommended)"),
so the schema has no `model` field and a call that sends one is rejected by the `valibot`
schema before dispatch (proposal for using a strict schema).

The proposal to load the tool upfront sets `"anthropic/alwaysLoad": true` in the tool entry's `_meta` (proposal,
record).
Probe four measured that a tool whose `tools/list` entry carried that field was called directly,
with no `ToolSearch` before it,
and Claude Code's MCP page documents the field under "Mark a tool to load upfront or stay deferred" (record fact).
`@monochromatic-dev/mcp-stdio` had no `_meta` field on a tool definition,
so this needed an extension of that package (recorded from `src/protocol-tool.ts` and `src/server-types.ts`);
that extension has landed on main:
a tool can carry `_meta`,
and a tool that sets `receivesRequestMeta` gets the request's `_meta` as a second argument,
while a tool that asks and is sent no `_meta` object is refused with an invalid-parameters error
(record fact,
`doc/handover/claude-code-mcp-advisor-grilling.md`,
"Work underway").

Each call gets its own reviewer run,
with no queue and no limit of the server's own (settled,
Q29,
"Each call gets its own review (Recommended)").
`@monochromatic-dev/mcp-stdio` ran tool handlers one at a time in arrival order,
as its README stated,
so the server could not meet Q29 through the framework as it stood
(recorded from `package/mcp/stdio/README.md` and `src/transport-queue.ts`).
The library extensions this design asked for are opt-in per server or tool,
and every existing server keeps what it had (proposal,
answering review finding 4):

- the optional tool `_meta` field on a `tools/list` entry is additive;
- request `_meta` reaches a handler only for a server that asks for it;
- concurrent dispatch is opt-in for this server,
  while the default stays the serial queue
  that protects the bounded `response-store` of `package/search-fetch/mcp`;
- abort-on-cancel is opt-in for this reviewer,
  while the default stays finish-on-cancel,
  because killing an `mvm` VM creation mid-flight is worse than completing it
  (`src/transport-queue.ts`).

The step that extends the library ran the suites of the servers that already use it:
`package/mcp/stdio`,
`package/mcp/mvm` and `package/search-fetch/mcp`
(proposal,
answering review finding 4).
The extension has landed on main:
a tool that sets `receivesAbortSignal` gets an `AbortSignal` that a cancel of its running call aborts,
and a tool that sets `runsConcurrently` has its calls start as they arrive,
while tools that ask for neither run one at a time and finish on a cancel
(record fact,
`doc/handover/claude-code-mcp-advisor-grilling.md`,
"Work underway").

A cancelled call ends its reviewer's process (proposal,
record).
`@monochromatic-dev/mcp-stdio` let an already-running call finish and withhold its reply,
and passed no cancellation signal to a tool handler
(recorded from `package/mcp/stdio/README.md` and `src/server-tool-call.ts`);
the opt-in abort has landed as the extension this proposal asked for
(record fact,
`doc/handover/claude-code-mcp-advisor-grilling.md`,
"Work underway").

### How the server connects to Claude Code

`package/mcp/stdio/README.md` records two different Claude Code paths
(record fact,
"Clients this serves"):
in-session connection asks `server/discover` first and falls back to `initialize` only when that
probe returns a non-modern error,
so the in-session connection stays on this package's modern path;
the CLI health check (`claude mcp get` and `claude mcp list`) does not probe at all and sends
`initialize` as its only message,
so a modern-only server never passes those commands.
The interview's own session had `package/mcp/mvm` and `package/search-fetch/mcp` connected
through this library (record fact,
"The independent review and how it was weighed").
The [protocol negotiation record][protocol-negotiation]
documents the remote gate `tengu_mcp_protocol_negotiation_stdio` that defaults to off and can flip,
and states the two workarounds under "Verified workarounds":
accept the red `claude mcp get` line and verify elsewhere,
or serve both eras by answering `initialize` as well as `server/discover`
(reversing the modern-only scope decision and maintaining a legacy handshake and older result shapes).
The design gains a check in a real session right after the server is built (proposal,
answering review finding 2);
if that check fails,
the choice between staying modern-only and serving both eras is the owner's,
not this document's.

## One call from the tool call to the answer

This sequence is the design.
The source labels say which steps are fixed decisions and which are proposals.

1.  Claude Code starts the stdio server as a child process.
    Its environment holds `CLAUDE_CODE_SESSION_ID`,
    `CLAUDE_PROJECT_DIR` and `CLAUDECODE` in a headless session (record fact,
    probe one) and in an interactive session
    (record fact,
    the names read from the environment of the interview session's own servers on 2026-12-20,
    recorded under "The independent review and how it was weighed",
    and the names in `probe-four-what-the-server-recorded.txt`).
    A Fable caller gave the server the same structural inputs,
    environment variable names and `_meta` keys and types as a Haiku caller
    (record fact,
    `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md`,
    Question 7).
2.  Claude Code sends `tools/call` for `advisor`.
    For a direct tool call the request carries `_meta` with `claudecode/toolUseId`
    and a `progressToken` (record fact,
    probe one).
    For a call made from a script in Code Mode the request's `_meta` holds a
    `claudecode/toolUseId` that starts `repl_` and a `progressToken`
    (record fact,
    `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md`,
    Probe six).
    `@monochromatic-dev/mcp-stdio` validates the arguments against the advertised schema,
    then dispatches the handler (record fact,
    `package/mcp/stdio/README.md`).
    The handler must receive the request `_meta` and a cancellation signal;
    `package/mcp/stdio/src/server-tool-call.ts` passed only the validated arguments before the
    library extension landed,
    and the landed opt-in `receivesRequestMeta` and `receivesAbortSignal` carry them
    (record fact,
    `doc/handover/claude-code-mcp-advisor-grilling.md`,
    "Work underway").
3.  The server checks the settings file (settled location,
    Q14;
    keys under "Settings"),
    refuses when the tool is off or the settings are invalid,
    and refuses when the recursion marker variable is present in its own environment
    (adopted,
    recursion guard).
4.  The server finds the calling conversation (settled method,
    Q1;
    details under "Finding the calling conversation").
    For a direct tool call it confirms that a complete,
    parseable `assistant` record holding the call's `claudecode/toolUseId` appears in the file,
    and waits for that record when it does not yet.
    For a call made from a script in Code Mode the record lands after the call is over,
    so the server cannot wait for it;
    probe six measured that path
    (record fact,
    `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md`,
    Probe six),
    and the rule proposed for it is under "Finding the calling conversation".
5.  The server parses that file into the serialized conversation text
    (settled parser,
    Q4;
    contents under "What the serialized text holds").
6.  The server composes the reviewer request:
    the reviewer system prompt from `@monochromatic-dev/advisor-reviewer-prompt`
    (settled split,
    Q2 and Q15),
    the serialized conversation and the optional focus question (settled,
    Q24).
    The serialized text is sent in a data format in which conversation content cannot pass for the
    server's own headings (proposal,
    record);
    a heading cannot delimit the conversation because probe three's headings appeared in the
    conversation itself (record fact,
    "What that reviewer reported from its own seat").
7.  The server fits the text to the reviewer's limit under "When the text is too large",
    cutting whole messages from the middle and sending again after each refusal (settled,
    Q26).
8.  The server starts `claude -p` with the flags and environment under "Starting the reviewer",
    in the caller's project folder (settled,
    Q35),
    with the serialized text on standard input (proposal,
    following probes three and four).
    It sets the recursion marker variable (adopted) and
    `CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1` in the child environment only (proposal;
    the evidence that a reviewer run without it has the built-in advisor attached is weighed under
    "Starting the reviewer").
9.  On a refusal or failure,
    the server tries the next model in the ordered setting list
    (settled,
    Q9),
    keeping one call's deadline across the attempts (proposal).
    The server driving that fallback itself is a record proposal;
    so is counting an empty answer as a failure of that model.
10. The server reads the JSON result and renders the advice.
    The result names the model that answered and why an earlier model did not (settled,
    Q9);
    its last line says when the review saw a cut conversation (settled,
    Q26).
    The ledger holds no conversation or advice (settled,
    Q20).
11. The server writes one ledger line for the call (settled,
    Q20;
    details under "The call ledger") and returns the text as a text content block
    (`@monochromatic-dev/mcp-stdio` turns handler output into a result;
    record fact).
    A handler failure comes back as a result with `isError: true`,
    as `package/mcp/stdio/README.md` describes.

## Finding the calling conversation

Always serialize,
and never fork the live session (settled,
Q1).
The owner's answer:

> Fork the live session can't work because the model WILL get confused.
> Always serialize.
> How did you miss that?

The rejected alternative was forking the live session with `--resume` and `--fork-session`,
alone or with serializing kept for subagent callers (settled,
Q1).

### A direct tool call, which was measured

The server's environment holds `CLAUDE_CODE_SESSION_ID` (record fact,
probe one;
and the interactive measurement under "The independent review and how it was weighed").
The probe found the session file by looking across the Claude Code projects folder for a `.jsonl`
named after the session id (record fact,
`probe-two-server-source.txt`).
The server confirms the file by parsing complete lines and finding an `assistant` record that
holds the call's `claudecode/toolUseId` (proposal,
answering review finding 10);
a substring match on raw lines is not enough,
because a partially written trailing line can contain both substrings before it parses.
A trailing partial line is ignored until it parses as a complete record,
and a parser fixture covers that partial trailing line.
When the id is not in that file,
it searches the project's other session files and subagent files for that id (proposal).

The server waits for the record of the call before it reads,
because the session file is still being written while the tool runs.
One millisecond into the call the `assistant` record holding the tool call was absent;
fifty-one milliseconds in it was present (record fact,
probe two).
Reading before that record exists would serialize a prefix that lacks the call itself,
and would also fail the toolUseId confirmation.
Probe four ran this wait for the whole path from inside a live session and then serialized the
conversation (record fact).
The calling-session probes also found the `call-started` record for direct headless calls,
not only for scripts;
in a direct-call run no record except `call-started` held the call's id at 201 ms,
while the `assistant` records held it by 1005 ms
(record fact,
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md`,
Question 4 and "Planning statements these runs confirm,
contradict or leave open").
The wait is a bounded poll on the file named by the session id (proposal).
The bound is a shipped resource limit under rule `LQM`,
so no number is typed here before a measurement or an owner decision.

A calling session started with `--no-session-persistence` left no project folder or transcript
during or after the call,
while the server still received `CLAUDE_CODE_SESSION_ID` and the same `_meta`,
and the tool answered;
which diagnostic or refusal the advisor should return is left open
(record fact,
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md`,
Question 2).

After `/clear` the id in the server's environment names the conversation that was cleared:
the server process is not started again,
and the call lands in another session file (record fact,
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md`,
Probe seven).
The file written after `/clear` holds a `derived-from` record whose `sessions` list holds the old id,
and its records carry the old id as `session_id` beside their own `sessionId` (record fact,
Probe seven).
After a second `/clear` the newest file's `derived-from` record names only the file before it,
while the records of every file of that process still carry the environment's id as `session_id`
(record fact,
Probe eight).
So the finder takes the environment's id as the name of the calling process,
looks in the project folder for the files whose records carry it as `session_id`,
the file that id names among them,
and reads the one written last (proposal).
A resume inside one process is not probed (record fact,
Probe eight).

### A call from a script in Code Mode, which was measured on 2026-12-20

Probe six called the tool from a script in an interactive Code Mode session (record fact,
probe six in the probe record).

- The request's `_meta` holds a `claudecode/toolUseId` that starts `repl_`,
  and a `progressToken`.
- While the call runs,
  no record in the session file holds that id.
  Half a second after the server answered,
  an `assistant` record marked `madeBy` `other` and a `user` record held it.
  So the server cannot confirm a script's call by its own id,
  and cannot wait for it.
- While the call runs,
  the newest `call-started` record names the script tool,
  with an id that starts `toolu_` and a `lastRowUuid`,
  and an `assistant` record marked `madeBy` `model` already held that id 11 ms into the call.
  That record is the model's message that holds the script,
  and with it the call to the tool and its question.
- Messages the owner sends in the middle of a turn are `queue-operation` records,
  not `user` records (record fact,
  "What the session file holds in Code Mode").
  In the interactive session the `queue-operation` records with content held owner-typed text,
  a peer message,
  harness events and task notices;
  what reached the model from the queue was an `attachment` of type `queued_command` in the
  parent chain,
  carrying `origin` with a `kind`,
  `commandMode` and the rendered text
  (record fact,
  `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md`,
  "What a compaction leaves in an interactive session file").
  In that session a `user` record carries `origin` with `kind` `human`,
  everything else the owner sent arrived in the middle of a turn or as the answer to a question,
  and the conversation layer labelled many messages as the owner's
  (record fact,
  `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md`,
  "The record shapes of an interactive Code Mode session").

One rule for both ways of calling (proposal of the interviewing session,
not yet reviewed;
probe six is recorded in
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md`):
the server finds the session file by `CLAUDE_CODE_SESSION_ID`,
waits until the call named by the newest `call-started` record has its complete `assistant` record,
and serializes the conversation that ends at the newest record.
For a direct call that `call-started` record is the tool's own,
and its id equals the request's `claudecode/toolUseId`,
which confirms the file.
For a call from a script the id starts `repl_`,
the newest `call-started` record is the script's,
and nothing in the file confirms which script made the call;
the conversation up to the newest record is what the worker's context holds either way.
Probe six did not run scripts side by side.
A session with several scripts running and a subagent calling from a script are not covered by it
(record fact,
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md`,
Probe six).

## What the serialized text holds

The serialized text holds the latest compaction summary and everything after it (settled,
Q21,
"What the worker sees now (Recommended)").
It includes the worker's thinking (settled,
Q22,
"Include it (Recommended)").

The parser of session files is a package of our own (settled,
Q4,
"Write our own parser.").
No search for an existing reader was run in the interview,
and the Agent SDK's `getSessionMessages()` is not used (settled,
Q4).
Its package path is `package/claude-code-plugin/session-transcript` (settled,
Q16).
What record kinds it must read is under "The session file parser and the cost-dismissal reader".

The interactive session records add what the worker receives after a compaction
(record fact,
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md`,
"What a compaction leaves in an interactive session file" and
"What the session's own request log shows"):
after a compaction the worker still receives the records the boundary's
`compactMetadata.preservedMessages` list names as kept,
in rising line order and grouped into `assistant` and `user` messages,
with the summary in the first user message and attachments rendered as `system` between the kept
messages.
A walk of `parentUuid` from the newest record ends at the boundary and visits none of those kept
records.
The records the boundary leaves out between its head and tail are a script's own tool calls
(`assistant` records marked `madeBy` `other`) and their results;
a script's own tool calls never reach the model,
which sees the script's result instead.
An attachment reaches the model only when the record carries `rendered` and `renderedRole`,
and carries neither when it did not.
A script's result can reach the model as events in a `Poll` result:
when the record's text says there were no events,
an `attachment` of type `poll_events` with `endsRequest` true and its `parentUuid` naming the
`Poll` result can carry the event text in its `envelopes`,
so a reader that takes only the record's text loses it.
The session's own request log is incomplete:
some hashes in a request's `tail` have no `api-request-blob` record,
so the worker's last request cannot be rebuilt from `api-request` and `api-request-blob`,
and the log is a check,
not the parser's source;
the first request after a compaction had a blob for every message,
is the measured answer to what the worker's context holds after a compaction,
and maps to the session records as a check on what the parser produces.
The calling-session probes found the same missing tail blobs in the session file
(record fact,
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md`,
Question 5).

Proposals about the text's shape and completeness:

- Tool results are kept in full,
  including large outputs held in the session's `tool-results` folder (proposal,
  from the Pi tool-result-truncation precedent under "Precedent from the Pi advisor weighed under EPR").
  The calling-session probes measured that a large tool result sits under
  `<session-id>/tool-results/`,
  and the session row holds a line naming that file
  (record fact,
  `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md`,
  Question 4).
- The text is written in a data format in which conversation content cannot pass for the server's
  own headings (proposal,
  record).
- A record kind the parser does not know is skipped,
  counted,
  logged,
  and named in the result's last line (proposal,
  record).
  The record kind's name is the parser's own closed name for it;
  an unrecognized `type` field is named as the raw type string when printable (proposal).
- The serialized text reflects what the worker's context now holds.
  On an interactive Code Mode session the conversation layer returned the owner's mid-turn
  messages and question answers,
  and a `user` record carries `origin` with `kind` `human`
  (record fact,
  `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md`,
  "The record shapes of an interactive Code Mode session").
  The reviewer's report that each script tool call appeared a second time with an empty result
  is not what reaches the model,
  because a script's own tool calls never reach it
  (record fact,
  `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md`,
  "What the session's own request log shows").
  The thinking text rather than `[thinking]` remains a proposal from the unverified report
  (proposal,
  "What that reviewer reported from its own seat").

Project instructions are recorded in the session file:
an `attachment` record of type `instructions` and an `api-request-blob` system prompt message hold
the loaded `CLAUDE.md` text,
and after a compaction the first request wrote instructions and file references again
(record fact,
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md`,
Question 4,
and
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md`,
"What the session's own request log shows").
Whether the serialized text takes them from that attachment or the server reads project files
itself is open (record fact,
"What is not known").

## When the text is too large

The owner decided (settled,
Q26,
"Keep the head and the tail (Recommended)"):

- whole messages are cut from the middle around a marker that says how much was left out;
- the server sends again after each refusal;
- the result's last line says the review saw a cut conversation.

That code lives in `package/advisor/evidence-size` (settled,
Q15).

The split moves these functions unchanged from the Pi core into `evidence-size`
(proposal,
answering review finding 11):
`sizeRefusalNumbers` and `readCount` from `size-refusal-numbers.ts`;
`shrinkAdvisorEvidence`,
`EVIDENCE_CANNOT_BE_SHORTER`,
`roomAfterRemoving`,
`budgetFromStatedSizes`,
`tokenAllowance`,
`statedAllowance`,
`removablePartChars` and `cutTo` from `evidence-shrink.ts`;
and `truncateContext` from `context.ts` with `CONTEXT_TRUNCATION_MARKER` from `constants.ts`.
The Pi core imports them back from `evidence-size`,
so the Pi advisor's character-level shrink and its whole-part removal behave exactly as they do today;
a characterization test pins the Pi core's current output before and after the split (proposal).
`evidence-shrink.ts` already removes one whole middle part per size-less refusal through
`removablePartChars` (source read),
and Q26's whole-message cutter builds on that part-removal rather than starting from nothing
(proposal).
The whole-message cutter and its omission-count marker are new code in `evidence-size` that only
the MCP server calls (proposal);
Pi core behavior is not changed by it.

Probe four measured one refusal shape from `claude -p`:
nine megabytes on standard input returned `result` "Prompt is too long",
`is_error` true,
`terminal_reason` `blocking_limit`,
cost zero,
exit status 1,
and no sizes (record fact,
probe four).
`size-refusal-numbers.ts` therefore finds no size in that text (source read),
and the Q26 rule of sending again after each refusal is what moves the next attempt forward
(proposal for the algorithm:
cut more whole messages,
not a typed character number).

A second shape was measured on 2026-12-20,
when the request is sent and the API refuses it:
`terminal_reason` `prompt_too_long`,
`api_error_status` 400,
and a result text that names the size of the request and the limit as estimates
(record fact,
`doc/handover/claude-code-mcp-advisor-grilling-evidence/two-shapes-of-a-size-refusal-from-claude-print.txt`).
The server recognizes both shapes by their fields;
when a refusal names both numbers the next fit takes its room from them with a stated margin,
and when it names none the next fit takes half the characters of the last,
so the number of attempts does not grow with the number of messages.
On a real conversation of about 2.3 million bytes and a reviewer of 200,000 tokens,
one refusal was followed by one fit and an answer
(record fact,
`doc/handover/claude-code-mcp-advisor-grilling-evidence/the-built-server-called-from-real-sessions.txt`).

The reviewer's context window is read from what `claude -p --output-format json` reports,
never typed as a number (proposal;
rule `OLR`).
Probe four names the answering model under `modelUsage` (record fact);
`long-conversation-review-by-fable-result.txt` records `contextWindow` and `maxOutputTokens` for
its model (record fact,
`doc/handover/claude-code-mcp-advisor-grilling-evidence/long-conversation-review-by-fable-result.txt`);
whether a refused run reports a context window there is a probe.
Before any run reports it,
the server has no typed window and learns from refusals (proposal).

The retry after a refusal shares the call's deadline (proposal),
as the Pi core's size-refusal retry keeps the same deadline and the long-session failure record
diagnoses fresh timers as a defect (precedent weigh below).
The result's last line gets its cut notice from the same code that produced the cut (proposal).

## Starting the reviewer

The server starts the reviewer with `claude -p` itself and returns what that run answers
(settled reviewer runtime;
the owner's request and clarification quote `claude -p`).
It runs under the login the calling session uses;
`claude --help` says `--bare` never reads OAuth,
so a subscription login rules `--bare` out (accepted).

Every flag and what it is for:

- `--print`:
  one non-interactive run that prints one answer and exits (record fact,
  probes one to four).
- `--model <model>`:
  the reviewer model for this attempt,
  from the ordered setting list (settled,
  Q8 and Q9;
  probe four used `--model fable`).
- `--fallback-model <model>`:
  probe four started `--model fable --fallback-model opus` and Fable answered in 37 s;
  a shell run with an unrecognized `--model` and `--fallback-model haiku` was answered by
  `claude-haiku-5-5` (record fact,
  probe four).
  The record proposes that the server drives the fallback itself,
  one model after another,
  so it can say why the first did not answer (proposal,
  record);
  whether this flag is then unused is part of that proposal.
- `--system-prompt <text>`:
  the reviewer system prompt from `@monochromatic-dev/advisor-reviewer-prompt`
  (proposal,
  following probes three and four,
  which answered as a reviewer with it).
- `--tools ''`:
  no client tools for the reviewer (settled,
  Q10,
  "No tools (Recommended)");
  request captures show the request still carries the server-side built-in `advisor` tool under
  `--tools ''` until `CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1` disables it (record fact,
  `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md`).
- `--safe-mode`:
  probe two used it and probe four passed it (record fact);
  it is an implementation proposal here (proposal),
  since the record's adopted list names only `--strict-mcp-config` and no tools.
- `--strict-mcp-config`:
  part of the recursion guard,
  keeping the reviewer from loading MCP servers (adopted;
  probes one to four used it);
  request captures and the `stream-json` init event showed such runs sent no MCP servers
  (record fact,
  `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md`,
  "What these runs say about Starting the reviewer").
- `--no-session-persistence`:
  the reviewer's own run is not kept (settled,
  Q20);
  probes used this flag and probe one showed the reviewer run left no file in the projects folder (record fact).
  Passing the flag is a proposal for meeting Q20.
- `--output-format json`:
  proposal;
  the probes used it and the result carries the answer and `modelUsage` (record fact,
  probe four);
  `probe-two-server-source.txt` captured `usage`,
  `modelUsage`,
  `total_cost_usd` and `num_turns`
  but no JSON timing field,
  and its `ms` was wall time the server measured itself (source read,
  answering review finding 12);
  `long-conversation-review-by-fable-result.txt` holds the JSON timing fields `duration_ms`,
  `duration_api_ms` and `ttft_ms` and the token fields
  (record fact,
  `doc/handover/claude-code-mcp-advisor-grilling-evidence/long-conversation-review-by-fable-result.txt`).
- `--effort <level>`:
  the long-conversation run passed `--effort xhigh` (record fact,
  `long-conversation-review-by-fable-result.txt`);
  the level itself is measurement pending and the option is a proposal.

Not flags of the design:

- `--resume` and `--fork-session`:
  rejected with the fork option (settled,
  Q1).
- `--bare`:
  ruled out by the subscription-login dependency (accepted),
  and Claude Code's headless page says it will become the default for `-p` in a future release
  while naming no flag to turn it off (record fact).
- `--max-budget-usd`:
  the probes passed it as their own safety cap;
  a call has no money cap (settled,
  Q43,
  "No cap (Recommended)"),
  so the deadline is its only bound and the ledger records what it used.

The reviewer runs in the caller's project folder (settled,
Q35),
which the server takes from `CLAUDE_PROJECT_DIR` with the server's working directory as fallback
(the environment variable is a record fact from probe one and the interactive measurement).
Request captures ran the reviewer in a throwaway Git folder holding a `CLAUDE.md` under
`--safe-mode`:
the file's text did not reach the request,
and only the working-directory and git-repository environment lines differed between an empty
folder and the Git folder;
the JSON input token totals did not distinguish the two folders at that resolution
(record fact,
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md`,
Questions 4 and 7).
The request without `--safe-mode`,
where Claude Code's documentation says found `CLAUDE.md` files load,
and the folder the advisor server passes through `CLAUDE_PROJECT_DIR`,
since every reviewer probe chose its own working folder,
remain open
(record fact,
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md`,
"What these runs say about Starting the reviewer").
The serialized text goes on standard input,
as probes three and four passed it (record fact,
proposal for keeping that form).
The reviewer answers with its own working folder named in its reply,
so Claude Code tells it where it runs even under `--system-prompt` (record fact,
probe three).

Request captures on `haiku` with the reviewer flags settled that every item the long-conversation
reviewer reported reaches the request:
the built-in advisor tool and `# Advisor Tool` guidance,
the owner's auto-mode deny rules,
the owner's email address,
an additional working folder,
an environment block and a line naming the Claude Agent SDK,
beside the reviewer prompt
(record fact,
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md`,
Question 1).
Those runs unset every `CLAUDE` variable,
so whether the long-conversation run had identical settings and inherited `CLAUDE` variables is
left open (record fact,
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md`).

Request captures on `haiku` and `sonnet` measured the attached side directly
(record fact,
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md`,
Questions 1 to 3 and "What these runs say about Starting the reviewer"):
without `CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1` the captured request's tool list held the
built-in `advisor` tool and the system-role message held `# Advisor Tool`;
with the variable both were gone;
the `stream-json` init event's `tools` field was empty even in a run whose request carried the
advisor tool,
so the request's `tools` array and guidance decide the question;
`fable` and `opus` runs remain open.
The prior evidence for the attached side has pieces of different strength (record fact,
answering review finding 7):

- a reviewer's own report:
  the long-conversation reviewer wrote that its prompt carried the built-in advisor's tool and
  guidance although it ran with `--tools ''` and `--safe-mode`;
  the interview record labels this a report by a model about its prompt,
  not checked against a recorded request;
- a line on standard error from a run shaped like a reviewer's:
  probe four's shell run with a model name Claude Code does not know,
  and without the variable,
  printed "Advisor disabled" and gave as its reason that the base model has no advisor rank;
  so such a run weighs the built-in advisor for its model,
  which was not a tool list of a reviewer run;
- probe four's first run:
  with the owner's settings as they are,
  the calling session chose the built-in advisor and the probe server recorded no call,
  which shows the built-in advisor active in the calling session with the owner's settings,
  not a reviewer run's tool list.

Request captures with the reviewer flags on `haiku` also settled which single candidate removes
which reported item (record fact,
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md`,
Question 2):

- `CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1` removes the built-in advisor tool and its guidance and
  removes no other listed item;
- `--setting-sources` with an empty list,
  `project` or `local` removes the advisor tool and guidance,
  the auto-mode deny rules and the additional working folder,
  and leaves the owner's email address,
  environment block and Claude Agent SDK line;
  `--setting-sources user` kept every item,
  so the removed items came from the user settings source;
- `--exclude-dynamic-system-prompt-sections` removes none of the listed items,
  and `claude --help` says it is ignored with `--system-prompt`;
- a minimal environment holding `HOME`,
  `PATH`,
  `TERM`,
  `XDG_RUNTIME_DIR` and `LANG` removes none of the listed items,
  and changes only whether the `Shell:` line carries a login-shell annotation.

So `--system-prompt` with `--safe-mode` does not make the prompt the server's alone.
`fable` and `opus` runs,
inherited `CLAUDE` session,
socket and token variables,
and the recursion guard's marker variable remain open,
and no flag was found that removes the remaining email address,
environment block and SDK line
(record fact,
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md`,
"What these runs say about Starting the reviewer").
The design makes no claim that it is solved today.

Reviewer effort is decided by measurement,
not yet measured (measurement pending):
the Pi advisor uses the highest level below `max` because `max` calls time out there;
whether that holds for `claude -p` is measured with the deadline on the same recorded sessions
(record fact).
One long run at effort `xhigh` took 5 min 22 s and is recorded under "The deadline".

The recursion guard (adopted) has two parts,
as rule `SPG` requires:

- the reviewer runs with `--strict-mcp-config` and no built-in tools,
  so it cannot call this server again,
  and
- the server sets a marker variable in the reviewer's environment and refuses a call made under
  that marker.
  The variable name is a proposal;
  its exact spelling is not settled.

## Model choice, fallback and the answer text

The reviewer's model is one setting,
`fable` unless the owner changes it,
and the tool has no model parameter (settled,
Q8).

When a reviewer model refuses or fails,
the setting is an ordered list,
`fable` then `opus` unless the owner changes it,
and the result names the model that answered and why the first did not
(settled,
Q9,
"Fall back,
and say who answered (Recommended)").
The probe's `--model opus` answered as `claude-opus-5-5` (record fact,
probe two),
probe four's Fable reviewer answered as `claude-fable-5-2` (record fact,
probe four),
and the JSON names the model that answered under `modelUsage` (record fact,
probe four).
The owner's user settings name `fable` as `advisorModel` (record fact,
a `jq .advisorModel` read on 2026-12-20).

Proposals from the record about how a model failure is handled:

- The server drives the fallback itself,
  one model after another,
  so it can say why the first did not answer (proposal,
  record).
- An empty answer counts as a failure of that model,
  and the next model in the list is asked (proposal,
  record).

Measured facts bearing on those proposals (record fact,
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md`,
Questions 5 and 6):
a shell run with `--model claude-nonexistent-model-9 --fallback-model haiku` was answered by
`claude-haiku-5-5` named under `modelUsage`,
with a line tagged `claude-code:unrecognized_model` on standard error;
the JSON held no field saying why the first model did not answer,
only `modelUsage` named the fallback model,
and the original model name appeared in no JSON field.
A local endpoint stand-in for an overloaded first model fell back to the second model after
retries,
while a stand-in rate-limit answer did not fall back within its configured retries;
both left standard error empty with no reason in JSON,
only the debug file recording the errors,
and neither is evidence about the real provider's refusal messages.
A real plan-limit or provider refusal was not produced,
and whether `--fallback-model` acts on one has not been seen.
At `CLAUDE_CODE_MAX_OUTPUT_TOKENS` 64 and 256 an answer cut by the output limit came back with
`is_error` true,
`subtype` `success`,
`stop_reason` `stop_sequence`,
`terminal_reason` `api_error`,
`api_error` `max_output_tokens`,
exit status 1,
and `result` holding the API error string rather than the partial answer;
a run at 1024 returned `is_error` false,
`subtype` `success`,
`stop_reason` `end_turn`,
`terminal_reason` `completed`,
and a `result` that began mid-sentence rather than the requested essay.
The threshold and why the 1024 run reported completion with a mid-sentence result remain open.
The design proposes checking the result's terminal state before accepting its text (proposal);
the probes show the cut marked at 64 and 256 but not by the terminal state in the 1024 run
(record fact,
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md`).

The result's last line says when the review saw a cut conversation (settled,
Q26);
the result names the answering model and the fallback reason (settled,
Q9).
Naming the time taken and tokens used in that last line is a proposal:
Q20 places those fields in the ledger,
not in the result.
The model name comes from `modelUsage` (record fact,
probe four).
The proposal about unknown record kinds adds their names and counts to that last line
(proposal,
record).

### The call ledger

Every call writes one ledger line under `~/.local/state/monochromatic-dev/advisor`
(settled,
Q20,
"One ledger line per call (Recommended)").
The line holds:

- the time;
- the calling session's id and the tool call's id;
- the model that answered and any fallback reason;
- the size of the serialized text;
- tokens,
  seconds and how the call ended.

It holds neither the conversation nor the advice,
and the reviewer's own run is not kept (settled,
Q20).
How tokens are summed across a fallback attempt is a proposal (for example every attempt's usage),
because Q20 asks for one line per call.

## When the calling model is told to call the tool

The calling model is told to call the tool at three decision points (settled,
Q11,
"At three decision points (Recommended)"):

- before committing to an approach;
- when an error keeps recurring;
- before declaring the task done.

No Claude Code hook is used (accepted:
not used,
any Claude Code hook),
so the server cannot append to the system prompt the way the Pi adapter appends `MAIN_MODEL_GUIDANCE_PREFIX`;
that prefix is Pi-specific and stays with the Pi adapter,
and the Claude Code tool description and MCP `instructions` are their own text
(proposal,
answering review finding 14).
The three points go into the tool description and the server's MCP `instructions`
(the proposal for where;
`@monochromatic-dev/mcp-stdio` supports `instructions` in its server config,
recorded from its README).
The proposal that the tool asks to be loaded upfront (`"anthropic/alwaysLoad": true`) is under "The tool contract".

### A review in the background against the three decision points

Q11's three decision points and Q28's one-minute threshold pull against each other:
with `CLAUDE_CODE_MCP_AUTO_BACKGROUND_MS` at one minute,
a main-conversation call that runs past a minute moves to a background task and the model carries
on without the advice,
so the decision point is not gated;
real reviews routinely exceed one minute
(the long run took 5 min 22 s,
record fact).
The owner was told this consequence and the Code Mode caveat with Q30,
and chose that the guidance says nothing about waiting
(settled,
Q30,
"One minute,
no waiting sentence").
The design therefore proposes no wording telling the model to wait with a decision while a review
runs in the background;
the tension is a known consequence the owner accepted (settled,
Q30).
A verification case in an interactive session observes the backgrounded call and the model's continuation (record fact:
headless sessions never background,
so a headless check cannot show it).

## Settings

The settings live in one global file under `~/.config/monochromatic-dev`,
and there is no project file (settled,
Q14):

> ~/.config/monochromatic-dev,
> no project file support.

They do not live in the Pi folders (settled,
Q13,
the owner's question "Settings obviously shouldn't live in pi?"),
so `pi-advisor.json` and the Pi settings folders are not read by this server.

The record's proposal is the settings file `~/.config/monochromatic-dev/advisor/claude-code.jsonc`,
with keys for on or off and the ordered reviewer model list (proposal,
record).
The model list defaults to `["fable", "opus"]` under Q8 and Q9 (settled);
the key names and file name are proposals.
No extra reviewer-instruction key is proposed by the record.

No deadline key with a number ships until the measurement under "The deadline" is done
(settled,
Q12;
rules `LQM` and `OLR`).
Whether the settings carry a deadline at all,
or the server computes one from the measured value,
is an open design question.
Settings validation uses `valibot`,
as the core's config schemas do (proposal,
following the accepted dependency list's `valibot`).

Registration lives in Claude Code's own user settings,
not in this settings file (settled,
Q25,
"User scope,
every session (Recommended)"):
the server is registered at user scope with a permission rule in the owner's user settings that
lets headless sessions call the tool (settled,
Q25).
It follows `package/mcp/mvm` and `package/search-fetch/mcp`,
which register at user scope as `node` running the built `dist/final/node/index.mjs` (record fact).
The calling-session probes measured that `mcp__probe__*` in `permissions.allow` let a headless
session call the tool without `--allowedTools`,
and that a run with only project settings and no rule was refused with `permission_denials`
naming the tool and no server record;
with default settings and neither `--allowedTools` nor `--settings` the unrestricted call also went
through,
and what in the owner's settings or headless defaults allowed it was not read
(record fact,
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md`,
Question 6).
That the session,
not the owner,
makes the edits to the owner's `~/.claude.json` and user settings and shows them is a proposal
from the record (proposal,
record).

### Owner user settings that affect calls

These owner decisions change Claude Code's own user settings:

- Q28:
  `CLAUDE_CODE_MCP_AUTO_BACKGROUND_MS` is set to one minute
  (settled,
  Q28,
  "Set CLAUDE_CODE_MCP_AUTO_BACKGROUND_MS to 1min."),
  so a tool call of any MCP server that runs past a minute moves to a background task and the model carries on.
  The session had recommended leaving the threshold alone (record fact).
  Claude Code's MCP page says calls from code in Code Mode still wait up to ten minutes,
  and the owner's sessions use Code Mode;
  the owner was told with Q30 and chose "One minute,
  no waiting sentence" (settled,
  Q30).
  The tension with Q11 and the absence of waiting guidance are under "A review in the background
  against the three decision points".
- Q31:
  the Q27 exception stands beside the record as one sentence in `autoMode.allow` of the owner's user settings (settled,
  Q31,
  "An allow sentence in autoMode"),
  and the sentence the owner saw is:

  > Starting claude -p on Fable or Opus is allowed when the run is the advisor MCP server's reviewer,
  > or a measurement of it that the owner asked for.

- The permission rule that lets headless sessions call the tool (settled,
  Q25).

## What a subagent caller gets

A subagent that calls the tool gets its own conversation reviewed,
and the tool refuses with the reason when the call cannot be traced to a file
(settled,
Q23,
"Its own conversation (Recommended)").
The calling-session probes measured that a subagent's records sit in its own file under
`<session-id>/subagents/agent-<id>.jsonl`,
with a `.meta.json` beside it,
that the `assistant` record holding the call's `claudecode/toolUseId` was in that file 202 ms into
the call,
that the parent file never held that id,
and that `CLAUDE_CODE_SESSION_ID` named the parent root file,
not the subagent file
(record fact,
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md`,
Question 1 and Question 8).
So the server looks in the subagent's own file under the session's `subagents` folder and finds it
by the same `claudecode/toolUseId` search;
the environment id alone cannot find it (proposal,
confirmed as needed by that probe record).
How a deeper subagent or several subagents would be traced,
and whether a subagent's own conversation file always contains the whole conversation the owner
chose to review,
remain open (record fact,
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md`,
"Planning statements these runs confirm,
contradict or leave open").

## Pieces split out of the advisor core

`package/advisor/core` is the shared Advisor core;
its README names its ports (model resolution,
transcript,
theme),
and its pipeline is typed on `@earendil-works/pi-ai` and picks reviewers from a provider registry
(record fact,
core README).
`src/constants.ts` holds `ADVISOR_SYSTEM_PROMPT`,
the truncation marker and the calling model's guidance text;
it imports nothing from Pi,
but one of its types comes from `src/operation-types.ts`,
which does (record fact,
interview record).
Other Pi-free files include `evidence-shrink.ts`,
`size-refusal-numbers.ts`,
`advisor-deadline.ts`,
`config.ts` and `config-schemas.ts`
(record fact,
an `rg` over `src` on 2026-12-20).

Q2 settled the split principle:

> You're supposed to split up even existing packages when you see a const could be useful but is entangled.

This follows rule `XPK` in `AGENTS.md`.
The rejected alternatives were writing the reviewer prompt a second time,
and taking the whole core with its `@earendil-works/pi-ai` peer dependency for one constant
(settled,
Q2).

Two new packages (settled,
Q15):

- `package/advisor/reviewer-prompt`,
  `@monochromatic-dev/advisor-reviewer-prompt`:
  holds the reviewer system prompt `ADVISOR_SYSTEM_PROMPT` from `constants.ts`
  (proposal for the exact split).
  The calling-model guidance text `MAIN_MODEL_GUIDANCE_PREFIX` is Pi-specific,
  because it tells the caller to use `advisor({})` and a `model` argument and names an eligible scoped-model set;
  it belongs to the Pi adapter and moves there from the shared core (proposal),
  and the Claude Code tool description and MCP instructions are their own text
  (proposal,
  answering review finding 14).
  Imported afterwards by `package/advisor/core` and by `package/advisor/claude-code-mcp`
  (proposal,
  from Q2's both-sides rule).
- `package/advisor/evidence-size`,
  `@monochromatic-dev/advisor-evidence-size`:
  holds the unchanged functions listed under "When the text is too large",
  the truncation marker and `truncateContext`,
  plus the new whole-message cutter Q26 needs that only the MCP server calls
  (proposal,
  answering review finding 11).
  Imported afterwards by `package/advisor/core` and `package/advisor/claude-code-mcp`
  (proposal).

### Import paths of each proposed module

The interview record lists as unknown whether the pieces split out of the advisor core import Pi
types through other files (record fact,
"What is not known").
The imports were followed to the end in the working tree on 2026-12-20.

`package/advisor/reviewer-prompt`:

- `ADVISOR_SYSTEM_PROMPT` is a string constant with no imports when it moves into a new file,
  so no path from it reaches a Pi type.
- The existing `constants.ts` does reach a Pi type through a type-only edge:
  `constants.ts` imports `AdvisorRequestRecovery` from `operation-types.ts`,
  and `operation-types.ts` imports `Usage` from `@earendil-works/pi-ai`.
  Moving only the reviewer prompt leaves that type edge behind in the core.
  If the marker moves too (see below),
  the core's remaining constants keep their own type import or change it,
  and the new package still has no Pi path.
- Taking the whole `constants.ts` into the new package would carry that Pi type path with it,
  so the split takes the reviewer prompt alone (proposal).
- `MAIN_MODEL_GUIDANCE_PREFIX` is not part of this package:
  it belongs to the Pi adapter and moves there from the shared core (proposal,
  answering review finding 14),
  so its Pi wording never becomes Claude Code guidance.

`package/advisor/evidence-size`:

- `size-refusal-numbers.ts` has no imports;
  its prose mentions the Pi AI source list it copied,
  not a module edge.
  No path reaches a Pi type.
- `evidence-shrink.ts` imports:
  - `maximumTextCharactersForTokens` from `@monochromatic-dev/agent-harness-shared-model-selection/ts`,
    which lives in `token-estimate.ts` with no imports;
    the `model-selection` package declares no `@earendil-works` dependency and its source has no
    import of one (the only hits are a test and prose comments),
    so this edge reaches no Pi type;
  - `CONTEXT_TRUNCATION_MARKER` from `constants.ts`,
    a string constant with no Pi type;
  - `truncateContext` from `context.ts`;
  - types from `size-refusal-numbers.ts`.
- Importing `context.ts` directly would reach Pi types:
  `context.ts` imports type `Api`,
  `AssistantMessage` and `Model` from `@earendil-works/pi-ai`;
  it also imports `context-user.ts`,
  which imports `UserMessage` from `@earendil-works/pi-ai`;
  `ports.ts`,
  which imports `@earendil-works/pi-ai` types;
  `types.ts`,
  which imports `@earendil-works/pi-ai`,
  `typebox` and `operation-types.ts`;
  and `context-entry.ts`,
  which imports `ports.ts`.
  Therefore `truncateContext` and the marker must move out of `context.ts` and `constants.ts` into `evidence-size`,
  and `context.ts` must import them back from `evidence-size`
  (proposal).
  `truncateContext` itself uses only the string argument,
  `Math` and the marker,
  so its new home reaches no Pi type.
- The whole-message cutter Q26 requires is new code over message strings or message records
  that only the MCP server calls;
  as proposed it imports nothing from the core and reaches no Pi type (proposal,
  answering review finding 11).

So neither proposed package needs a Pi type path once the reviewer prompt moves alone,
the marker and `truncateContext` leave `context.ts`,
and the whole-message cutter stays core-free and MCP-only (proposal).

The Pi and DSH adapters then import `@monochromatic-dev/advisor-core/ts` and the two split
packages only where they need them (proposal).
The core keeps its `@earendil-works/pi-ai` peer dependency for its pipeline;
the MCP server takes neither the core package nor `@earendil-works/pi-ai` at run time
(accepted:
`@earendil-works/pi-ai` is not used at run time).

## Precedent from the Pi advisor weighed under EPR

Rule `EPR` in `AGENTS.md` now reads:

> Research precedent before offering options;
> if the repo runs one,
> read its full docs and config;
> adopt unasked answers whose reason holds.
> "Think in X":
> list all of X's features and ask which to omit.

The owner accepted this text as Q19 (settled,
Q19).
The interview record names five Pi advisor records nobody had read for this design (record fact,
"What is not known");
all five were read whole for this revision.
For each:
what it decided or diagnosed,
the reason,
whether that reason holds for a reviewer started as `claude -p`,
and what the design takes where it holds.

### Answer substitution

`doc/handover/pi-advisor-answer-substitution.md`:

- What it diagnosed:
  a Pi Advisor review of a primality task supplied a near-final five-part answer;
  the caller's free-form focus question asked for exactly five explanations,
  and the system prompt's "Do not perform the primary task" did not hold.
  The interface had no structural distinction between a review request and a task request.
  The user rejected the typed-focus and symbolic-findings recommendation,
  because it reduces expressiveness (record decision).
  The corrected recommendation is a persisted two-phase checkpoint:
  the primary agent persists an artifact,
  then the review call carries only that checkpoint id and optional model routing.
  No production code was changed and that recommendation awaited acceptance.
- The reason:
  prompt wording alone cannot enforce a reviewer role over free-form input and unrestricted output,
  and a grammar that rejects answer-like prose also rejects legitimate rich review.
- Does it hold for `claude -p`?
  Yes.
  The server takes an optional free-form `question` (settled,
  Q24) and returns unrestricted reviewer text;
  a caller can still ask the reviewer to do the primary task,
  and the same reviewer prompt is not an enforcement boundary.
  The Pi record's specific remedy is not an accepted decision for this server:
  it was not accepted in Pi,
  and a checkpoint-only input would narrow the Q24 parameter the owner chose.
- What the design takes:
  keep the reviewer prompt's prohibition and evaluator framing (proposal);
  do not adopt a finite findings schema or fixed renderer for output confinement,
  because that record's owner rejection of expressiveness loss is an owner decision to respect
  (record decision);
  treat answer substitution as a residual risk and probe a task-performing question in verification (proposal);
  do not claim deterministic prevention from the prompt (proposal).

### Prior review context

`doc/planning/pi-advisor-prior-review-context.md`:

- What it decided:
  issue #407 to flip the default and exclude prior Advisor outputs was withdrawn at the user's
  request and closed as not planned (record decision),
  keeping the current default and the existing opt-out;
  no replacement design was accepted.
  It diagnosed that the existing switch removes original Advisor tool results and manual-review
  messages but leaves call questions,
  assistant restatements,
  user references and compaction summaries,
  so exclusion does not make a review blind;
  prior reviews can be evidence for follow-ups;
  the issue showed no measured review-quality benefit,
  and prior reviews were about 0.56 percent of the long-session incident's context.
- The reason:
  filtering one artifact does not filter its conclusions through other channels,
  and discarding prior reviews loses relevant evidence without a demonstrated gain.
- Does it hold for `claude -p`?
  Yes in kind.
  The server serializes a session file;
  if previous advisor calls and results are in that conversation,
  removing only one record kind would leave paraphrases and questions,
  and a claim of blind review would be false.
  The Pi percentages are one incident and are not transferred as measurements.
- What the design takes:
  do not filter prior advisor call records or advice out of the serialized text by default,
  and claim no blind review (proposal,
  following the withdrawn issue's decision as a record decision);
  Q21's compaction boundary and Q22's thinking inclusion already decide what the conversation holds,
  and no prior-review toggle is proposed in settings (proposal).
  A purpose-specific fresh-assessment contract would need its own owner decision (proposal).

### Reasoning output exhaustion

`doc/troubleshooting/pi-advisor-reasoning-output-exhaustion.md`:

- What it diagnosed:
  a Kimi K3 review spent 15,664 of a 16,384-token output budget on reasoning,
  then returned partial text and ended mid-sentence with `stopReason: "length"`;
  the header's `full` described input truncation only;
  a global cap above a model's advertised maximum was not clamped by Pi AI.
  The resolution raised the default to 32,000 output tokens and made selection and explicit calls
  check advertised output capacity;
  the visible-answer reserve after reasoning is still not split,
  and a focused follow-up or split review remains the workaround.
  The same shape recurred in the DSH variant.
- The reason:
  reasoning and visible output share one output budget,
  so high reasoning can exhaust the response mid-answer,
  and a raised cap must not exceed a model's advertised output maximum.
- Does it hold for `claude -p`?
  Partly.
  The `claude -p` reviewer's output also includes thinking
  (probe four's long run reported 29,945 output tokens of which 27,206 were thinking),
  so an answer can be cut by an output limit after the input fit.
  The Pi-specific configured-cap-over-model-maximum cause does not transfer while the server sets no output cap;
  if the server ever asks for a cap,
  the model's advertised maximum still applies.
  Probes of the reviewer run measured that at output limits 64 and 256 the JSON result held the API
  error string,
  with `is_error` true,
  `subtype` `success`,
  `stop_reason` `stop_sequence`,
  `terminal_reason` `api_error` and exit status 1,
  not the partial answer;
  a run at 1024 returned `is_error` false,
  `subtype` `success`,
  `stop_reason` `end_turn`,
  `terminal_reason` `completed`,
  and a `result` that began mid-sentence (record fact,
  `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md`,
  Question 5).
- What the design takes:
  inspect the JSON result's terminal state or stop reason for an output-length cut before
  treating its text as a complete review (proposal);
  the probes mark the cut at 64 and 256 but the 1024 run reported completion with a mid-sentence
  result,
  and the threshold and cause remain open (record fact,
  `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md`,
  Question 5).
  The design does not get an automatic retry from Q26,
  which covers a too-large input;
  a cut answer is proposed as a failure of that model or as a clearly marked incomplete answer
  (proposal).
  Do not equate complete serialized input with a complete answer (proposal).

### Tool result truncation

`doc/troubleshooting/pi-advisor-tool-result-truncation.md`:

- What it diagnosed:
  Pi Advisor used the Pi coding agent's summarization serializer,
  which truncates each tool result to its first 2,000 characters plus a truncation note;
  complete source reads therefore reached the reviewer with omitted tails,
  and a successful primary read did not prove reviewer visibility.
  The workaround was shorter reads;
  no serializer replacement was adopted,
  and the record says a future local serializer proposal belongs in `doc/planning/`.
- The reason:
  a serializer built for compaction summarization drops tool-result tails that an exact-source review needs.
- Does it hold for `claude -p`?
  The specific Pi helper is not in the serialized path,
  because this server writes the text from its own session parser.
  The underlying reason holds:
  whatever serializer the server uses decides what the reviewer sees,
  and a summary helper's per-result prefix truncation would repeat the defect.
- What the design takes:
  the parser reads each tool result in full,
  including files in the session's `tool-results` folder,
  and the serialized text keeps it whole unless Q26 cuts whole messages for size (proposal).
  The calling-session probes measured that a large tool result sits in that folder and the session
  row holds a line naming the file (record fact,
  `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md`,
  Question 4).
  A parser test puts a tool result longer than 2,000 characters through and checks that its tail
  survives to the serialized text (proposal).
  This is the local serializer work that record calls for (proposal).

### Long-session provider failure

`doc/troubleshooting/pi-advisor-long-session-provider-failure.md`:

- What it diagnosed:
  Pi Advisor serialized the whole branch with `getBranch()` instead of the compaction-aware entries,
  sending about 1.5 million characters where 363 thousand were current;
  terminal provider errors came back as values,
  were retried with a fresh timeout each attempt,
  and an empty no-text error was stored as a successful "(advisor returned no text)";
  thrown errors lost details and the renderer printed `undefined` and `NaN`;
  nested usage was not returned at the top level;
  cost ranking rewarded the model admitted the larger inflated history;
  one provider failed with no compaction at all,
  and a proposed global 300,000-character default was rejected because no stable character cap existed across runs.
  Fixed in Pi:
  compaction-aware entries,
  one absolute operation deadline across attempts,
  terminal-state checks before retry,
  raw error rendering and shared deadline.
- The reason:
  a reviewer must receive the current compaction-aware context,
  share one deadline across attempts,
  classify terminal errors before retry or success,
  and keep diagnostics and usage instead of inventing empty success.
- Does it hold for `claude -p`?
  Yes for the server's own duties:
  the parser builds the Q21 compaction-aware view rather than the whole session file;
  multiple model attempts need one deadline;
  a JSON error or empty answer must not become a successful review;
  a failure must name the model and the reason rather than render blanks;
  and usage should be recorded from the result.
  The Pi-specific budgets and ranking do not transfer:
  Q8 and Q9 set an ordered model list rather than dynamic cost ranking,
  and Q12 forbids a typed time limit before measurement.
- What the design takes:
  Q21 already settles the compaction boundary (settled,
  Q21);
  one shared deadline across fallback attempts (proposal);
  check terminal states before retrying or returning text,
  and treat an empty answer as a failure of that model (proposal,
  record);
  put the model,
  fallback reason,
  time,
  tokens and how the call ended in one Q20 ledger line (settled,
  Q20);
  keep diagnostics from the JSON result and standard error without leaking conversation content
  (proposal);
  keep the context window read from the CLI rather than a typed character cap (proposal,
  as under "When the text is too large").

## The move of the advisor packages

The `search-fetch` move in [`doc/planning/search-fetch-cli.md`](search-fetch-cli.md),
"Layout and rename ledger",
is the pattern:
folder,
package name and consumers move together in one change,
and every generated or hand-maintained place that names the old path moves with them.

The rename ledger (settled,
Q15):

- `package/agent-harness-shared/advisor`,
  `@monochromatic-dev/agent-harness-shared-advisor` becomes `package/advisor/core`,
  `@monochromatic-dev/advisor-core`.
- `package/pi-plugin/advisor`,
  `@monochromatic-dev/pi-plugin-advisor` becomes `package/advisor/pi-plugin`,
  `@monochromatic-dev/advisor-pi-plugin`.
- `package/dsh-plugin/advisor`,
  `@monochromatic-dev/dsh-plugin-advisor` becomes `package/advisor/dsh-plugin`,
  `@monochromatic-dev/advisor-dsh-plugin`.

The tree was searched on 2026-12-20 for the three package names and the three folder paths with:

```sh
rg --hidden -l 'agent-harness-shared-advisor|pi-plugin-advisor|dsh-plugin-advisor' --glob '!.git/**' .
rg --hidden -l 'agent-harness-shared/advisor|pi-plugin/advisor|dsh-plugin/advisor' --glob '!.git/**' .
```

`--hidden` is needed because plain `rg` skips hidden folders such as `.github`,
and the move precedent requires a hidden-aware search (proposal,
answering review finding 9).
It finds the following places outside `doc/`,
each of which changes in the move:

- each moved package's `package.json` (`name`,
  `repository.directory`,
  `homepage`),
  and the two adapter manifests' workspace dependency key on the core package;
- every import of `@monochromatic-dev/agent-harness-shared-advisor/ts` in `package/pi-plugin/advisor/src`
  (eleven files:
  `command-message.ts`,
  `commands.ts`,
  `index.ts`,
  `operation-failure-accounting.ts`,
  `rendering.ts`,
  `run-context.ts`,
  `status.ts`,
  `tool.ts`,
  `types.ts`,
  `verify-host-progress.ts`,
  `verify-host.ts`) and in `package/dsh-plugin/advisor/src`
  (nineteen files:
  `catalog.ts`,
  `command.ts`,
  `config-state.ts`,
  `index.ts`,
  `message-map.ts`,
  `ranking-policy.ts`,
  `ranking-policy.unit.test.ts`,
  `run-context.ts`,
  `run-review.ts`,
  `run-review.unit.test.ts`,
  `session-event.ts`,
  `status.ts`,
  `status.unit.test.ts`,
  `theme.ts`,
  `tool.ts`,
  `tool-value.ts`,
  `tool-value.unit.test.ts`,
  `transcript.ts`,
  `types.ts`);
- `package/dsh-plugin/advisor/cordis.patch.yml`:
  the package row's `name` and the comments naming the package;
- the three package READMEs
  (`package/agent-harness-shared/advisor/README.md` with its name,
  provenance paths,
  moved-module paths and task commands;
  `package/pi-plugin/advisor/README.md` with its name,
  extension paths and task commands;
  `package/dsh-plugin/advisor/README.md` with its name,
  core path and task commands),
  and `package/pi-plugin/advisor/lint-boundaries.md`;
- each moved package's `BUILD` file and the root `BUILD`,
  whose `workspace_invalidation_sources` and `execution_dependencies` list the old
  `//package/...` paths and old relative dependency folders;
- `package/config/pnpr/config.yaml`,
  which lists the three package names and is generated by
  `pants --no-pantsd export-codegen //package/config/pnpr:generate.config`
  (recorded from that package's README;
  never hand-edited);
- `sandbox-deps.json`,
  generated from `pnpm-lock.yaml` by
  `pants --no-pantsd export-codegen //package/monorepo-task/pants-build:write.sandbox-deps`;
- `pnpm-lock.yaml`,
  regenerated with `pnpm install --lockfile-only` after the moves
  and the new manifests,
  with its diff inspected and unrelated drift reported separately;
  the `pnpm-workspace.yaml` `package/*/*` glob already covers `package/advisor/*`;
- `slopo.ignore.txt`,
  whose comment names `pi-plugin/advisor/src/tool-params.ts`;
- `package/pi-shared/extension-verification/src/the-plugin-verifications-that-fake-pi-by-hand.ts`
  and its `README.md` and `doc/` records naming `package/pi-plugin/advisor/src/...` paths;
- package docs naming old paths:
  `package/oxlint-plugin/no-restricted-syntax/doc/lint-suppression-boundaries.md`,
  `package/repository-move/cli/doc/lint/sequential-awaits.md`,
  `package/pi-plugin/rate-limit-fallback/doc/captures.md` (a capture record;
  give it a top-of-record note rather than rewriting the captured text),
  `package/ssg/aquati.cat/TODO.generalize-ssg.draft.md`,
  and `package/linter/monochromatic-lint/doc/a-survey-of-line-breaks-at-no-semantic-boundary/files.txt`
  (a survey input;
  leave it byte-stable and note the move if it is a kept record);
- documentation under `doc/` in these families:
  `doc/planning/` (including `package-category-rebalance.md`,
  the advisor planning pages and their evidence folders),
  `doc/troubleshooting/`,
  `doc/handover/`,
  `doc/decision/`,
  `doc/migration/`,
  `doc/agent/`,
  `doc/research/`,
  `doc/todo/`,
  `doc/audit/` and `doc/artifact/`.

Current docs among these get their paths and package names updated.
Historical records keep their original text and receive a top-of-record note naming the
current value and the move date,
as the move precedent in `doc/planning/search-fetch-cli.md` records;
JSON and JSONL evidence files stay byte-stable.
The interview record and probe record are historical records for path text;
the planning document itself names the new paths.
### Places outside the repository that name the old paths

The move also breaks the owner's live Pi and DSH advisors unless those host settings move with it
(record fact,
review finding 1 and the interviewing session's confirmation under "The independent review and how it was weighed"):

- `~/.pi/agent/settings.json` registers the extension by the `/home/user/Monochromatic/package/pi-plugin/advisor` path
  (line 8 at the review's read on 2026-12-20);
- `~/.dsh/profiles/advisor-fixture-minimal/package.json` links `@monochromatic-dev/dsh-plugin-advisor` to
  `link:/home/user/Monochromatic/package/dsh-plugin/advisor`,
  and its bundle patch list names the old package;
- `~/.dsh/profiles/web/pnpm-lock.yaml` and `~/.dsh/profiles/web/compatibility.json` carry the
  same old name and link path.

The move's ledger therefore carries a coordinated host-config step:
the owner approves the edits to those Pi and DSH settings,
and the same landed change points them at the new paths and names
(proposal,
answering review finding 1).
The host-config edit is the owner's to approve,
not an implicit cleanup;
until it lands,
the Pi and DSH advisors stop loading after the move.
The move's check shows both hosts loading the advisor from the new paths:
a Pi session loads the extension and a DSH session mounts a profile after the move,
in throwaway copies by default or on the owner-approved live settings (proposal,
rule `THR`).

History and current docs update as before.
After the move the same `rg --hidden` command must find no old path or name outside those noted histories and records,
and the Pi and DSH loading check must pass,
which is the check for this step (proposal,
answering review findings 1 and 9).

## The session file parser and the cost-dismissal reader

`package/claude-code-plugin/session-transcript` is the parser of Claude Code session files
(settled,
Q16).
Its output is the serialized text under "What the serialized text holds":
the latest compaction summary and what follows (Q21) and the thinking (Q22),
with the remaining completeness questions open.

### Record kinds and structure the record names

Besides `user` and `assistant` records,
the records name these kinds and folders (record fact,
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md`,
Question 4,
and
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md`,
"The record shapes of an interactive Code Mode session",
"What a compaction leaves in an interactive session file" and
"What the session's own request log shows"):

- `call-started`:
  exists for each script the model ran and none for a tool call made inside a script;
  the calling-session probes also found it for direct headless calls,
  so the "for each script" wording is narrower than what the file held.
- `queue-operation`:
  holds messages the owner sends in the middle of a turn,
  where they are not `user` records;
  in the interactive session what reached the model from the queue was an `attachment` of type
  `queued_command` in the parent chain,
  carrying `origin` with a `kind` (`human`,
  `task-notification` or `peer`),
  `commandMode` and the rendered text.
- `attachment`:
  carries `rendered` and `renderedRole` when it reached the model and neither when it did not;
  the `hook_success` and `poll_events` attachments carried neither;
  an `attachment` of type `instructions` held the loaded `CLAUDE.md` text.
- `api-request`:
  names a base request,
  a count of its messages to keep,
  and hashes of the messages added.
- `api-request-blob`:
  holds a message for a hash.
- `poll_events` attachment:
  can carry a script's result as events in the `envelopes` of an attachment whose `endsRequest` is
  true and whose `parentUuid` names the `Poll` result.
- `subagents` folder:
  a subagent's records sit in `<session-id>/subagents/agent-<id>.jsonl`,
  with a `.meta.json` beside it.
- `tool-results` folder:
  large tool outputs sit under `<session-id>/tool-results/`,
  and the session row holds a line naming that file.
- interactive Code Mode record kinds:
  `mode`,
  `permission-mode`,
  `repl-mode`,
  `ai-title`,
  `file-history-snapshot` and `file-history-delta`,
  which the headless sessions never wrote.
- compaction records:
  a `system` record with subtype `compact_boundary`,
  null `parentUuid` and `logicalParentUuid` naming the last record before the compaction;
  its `compactMetadata` holds `preservedSegment` with `headUuid`,
  `tailUuid` and `anchorUuid`,
  and `preservedMessages` with a `uuids` list not in line order;
  the anchor is the summary record,
  a `user` record with `isCompactSummary` and `isVisibleInTranscriptOnly` both true and a string
  `message.content`;
  `slug` appears on `user`,
  `attachment` and `system` records around a compaction.

The records also state structure (record fact,
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md`,
"Planning statements these runs confirm,
contradict or leave open",
and
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md`,
"What a compaction leaves in an interactive session file"):

- user and assistant records each name a parent record;
  calls run side by side were written as separate `assistant` records chained by `parentUuid`,
  each `user` tool result parented to its own call,
  and the calling-session probes did not show two user or assistant records sharing one parent;
- a tool call made inside a script is an `assistant` record marked `madeBy` `other` with an id
  starting `repl_`,
  timestamped at the moment the script ended;
  in the compacted interactive session the records between the boundary's head and tail that the
  `preservedMessages` list left out were a script's own tool calls (`assistant` records marked
  `madeBy` `other`) and their results,
  and a walk of `parentUuid` from the newest record ended at the boundary and visited none of the
  kept records.

`api-request` and `api-request-blob` were tried for rebuilding the worker's last context and cannot:
in the calling-session probe some `tail` hashes of the last request had no blob record anywhere in
the file,
the same missing tail blobs appeared in the second run and the compacted session,
and in the interactive session some of the hashes the requests name had no blob record,
so the log is incomplete and is a check,
not the parser's source
(record fact,
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md`,
Question 5,
and
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md`,
"What the session's own request log shows").
Whether those missing blobs are omitted on purpose or written elsewhere,
and whether the missing messages could be rebuilt from conversation records instead,
remain open (record fact,
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md`,
"Planning statements these runs confirm,
contradict or leave open").

What the parser must read beside `user` and `assistant` records was partly measured:
the conversation layer returned the owner's mid-turn messages and question answers,
an attachment reaches the model only when rendered,
a script's own tool calls never reach the model,
and a script's result can arrive as events in a `Poll` attachment
(record fact,
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md`,
"The record shapes of an interactive Code Mode session" and
"What the session's own request log shows").
The full schema of every record kind,
how `[thinking]` maps to thinking text and whether skill bodies and system reminders appear as
owner text,
the meaning of `isVisibleInTranscriptOnly` for the request,
and where the kept messages sit among the attachments after the summary remain open
(record fact,
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md`,
"Planning statements these runs confirm,
contradict or leave open",
and
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md`,
"What a compaction leaves in an interactive session file").
The parser work must study and settle each against real records (proposal).

A record kind the parser does not know is skipped,
counted,
logged,
and named in the result's last line (proposal,
record).
The parser makes one linear pass over each file with bounded memory per line (proposal,
from rule `RG2` for unbounded input).

### The cost-dismissal reader moving onto it

`package/claude-code-plugin/source/src/handler/cost-dismissal/transcript-read.ts`
reads the last 262,144 bytes (`TAIL_BYTES` in that file) of a Claude Code session file
(source read,
answering review finding 8).
For every row whose `message.content` is an array,
`claudeUnitsOf` collects each block's string `.thinking` and `.text` with no record type or role filter,
so rows other than `assistant` rows,
user rows included,
contribute their text too;
for Codex `response_item` rows it collects reasoning summary and content texts and assistant message texts,
and `readTextUnits` returns those units with the rows examined.
The interview record's description of it as assistant-only is narrower than the source.
Under the adopted parser decision,
that reader moves onto `@monochromatic-dev/claude-code-plugin-session-transcript/ts`
where the two overlap:
the JSONL row split,
the tail window drop of a partial leading row,
the non-JSON skip,
and Claude Code message text and thinking extraction (proposal).
The tests that pin the reader's present output with user-row and non-assistant fixtures
as well as the existing assistant thinking and malformed rows have landed on main
(record fact,
`doc/handover/claude-code-mcp-advisor-grilling.md`,
"Work underway").
The move keeps that current output for the fixtures;
whether the role-less collection is intended or a defect to fix separately is its own decision,
not folded into the move (proposal).
The Codex dialect stays in the cost-dismissal reader or moves behind the parser's own dialect boundary;
that choice is an open design item (proposal).
The cost-dismissal hook's current tests for tail reading and both dialects must keep passing
after the move (proposal;
rule `PKG`).

### Inventory of Claude Code session-file readers

The parser package's consolidation decision covers every reader the reviewers and source name
(proposal,
answering review finding 13):

- `package/claude-code-plugin/source/src/handler/cost-dismissal/transcript-read.ts`:
  tail windows,
  Claude Code rows without role filter,
  and Codex response items,
  as above;
  moves onto the parser where the two overlap.
- `package/pi-shared/subagent-driver/src/a-claude-transcript-read-as-the-answers-it-holds.ts`:
  reads `assistant` rows with `message.usage`,
  one per `message.id`,
  and deliberately no message text;
  its module doc names two more readers below.
  Whether it moves onto the parser's row model is open.
- `package/claude-code-plugin/source/src/handler/stop-reminder/continuation-depth.ts` with `transcript-batches.ts`:
  reads transcript tail batches for continuation depth,
  feedback rows and human-turn records,
  using a parsed hook transcript type;
  it must either use the parser's row/record layer or be scoped out with its reason.
- `package/claude-code-plugin/statusline/src/types.ts` and
  `package/claude-code-plugin/statusline/src/context-window.ts`:
  the usage-field readers named by the subagent-driver module doc;
  they consume Claude Code's usage payload and do not open the transcript file themselves.
- `package/claude-code-plugin/statusline/src/activity.ts` and
  `package/claude-code-plugin/statusline/src/activity-memory.ts`:
  read transcript tails in complete JSONL lines to extract an activity word;
  they either use the parser's complete-line layer or are scoped out with their reason.

The consolidation decision is a proposal:
the parser becomes the shared complete-line and record layer,
and each reader either moves onto it or is explicitly scoped out with its reason (proposal).

## Replacing the built-in advisor

The tool replaces Claude Code's built-in advisor (settled,
Q7,
"Replace the built-in one (Recommended)").
After the tool has passed its checks in a real session,
`CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1` goes into the owner's user settings
(settled,
Q7).
The owner's user settings currently name `fable` as `advisorModel` (record fact,
a `jq .advisorModel` read on 2026-12-20),
which matches the new default reviewer model (settled,
Q8).

Probe four measured what happens when both advisors are present (record fact,
probe four).
With the owner's settings as they are,
a session asked to consult the advisor called the built-in advisor and never the MCP tool of the same name;
it answered "The advisor agreed with `find`" after one turn,
and the probe server recorded no call.
With `CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1` in the calling session's environment and the reviewer's,
the session's first record was a call to `mcp__advisor__advisor` with a `question`,
with no `ToolSearch` before it,
and the `claude -p` reviewer exited with status zero after 37 s and answered as `claude-fable-5-2`;
the caller took some advice and declined some with reasons.
Request captures on `haiku` and `sonnet` measured the attached side on reviewer runs:
without the variable the captured request held the built-in `advisor` tool and its guidance,
and with it both were gone,
while `fable` and `opus` remain open
(record fact,
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md`,
Questions 1 to 3).
That evidence is weighed under "Starting the reviewer" (proposal,
answering review finding 7).

Two dated facts from Claude Code's [advisor page][built-in-advisor-ends] (record fact,
quoted in the interview record):
the built-in advisor is deprecated and turns off on 2027-01-05 UTC for Claude subscriptions
and Console accounts,
and `CLAUDE_CODE_ENABLE_DEPRECATED_ADVISOR=1` keeps it on afterwards.
The new server is therefore the replacement before that date,
and the owner's confirmation settles when the setting is applied (proposal:
after the real-session verification below,
on the owner's decision).

Replacement is verified at the user boundary in a throwaway profile,
not by editing the owner's settings first (proposal,
rule `THR`):
with the disable variable set in both the calling session and the reviewer's environment,
the built-in advisor is absent from the MCP call path and `mcp__advisor__advisor` answers;
request captures measured a reviewer run's tool list with and without the variable on `haiku`
and `sonnet`,
leaving `fable` and `opus` open (record fact,
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md`,
Questions 1 to 3).
Q25 adds the user-scope registration and permission rule,
Q28 adds `CLAUDE_CODE_MCP_AUTO_BACKGROUND_MS` to the owner's user settings,
and Q31's allow sentence is already in `autoMode.allow`;
their Code Mode limit is under "Settings".

## The deadline

No deadline number ships until the reviewer has been run over recorded long sessions and the
limit is set from those runs (settled,
Q12,
"Measure first").
The session had recommended ten minutes,
and the owner chose measurement instead (record fact,
Q12).
Reviewer effort is measured with the deadline on the same recorded sessions (measurement pending).

What one long run cost (record fact,
"What a long conversation costs",
and `doc/handover/claude-code-mcp-advisor-grilling-evidence/long-conversation-review-by-fable-result.txt`):
the interview session written as text by probe three's `jq` program came to 834,817 bytes;
a Fable reviewer at effort `xhigh` (the command passed `--effort xhigh`) read it in 5 min 22 s,
with `duration_ms` 322201,
`duration_api_ms` 321895,
`ttft_ms` 297634,
347,991 input tokens and 29,945 output tokens of which 27,206 were thinking,
and 6.765672 USD in `total_cost_usd`.
That is one run on text from a program that drops much of the conversation,
so no limit is set from it (record fact).

The measurement plan (proposal):

- take recorded long sessions of the owner's,
  as the option the owner chose for Q12 said
  ("I run the reviewer over recorded long sessions of yours and set the limit from what those runs took"),
  covering lengths that reach a compaction summary and lengths that fill the reviewer's window;
  the reviewer runs under the owner's own login,
  so no new party reads them;
- run the real reviewer command over each recorded session across the default reviewer models,
  at the effort levels under test,
  interleaving runs with a same-shape control and reporting the spread before ranking them
  (rules `QNB` and `TVC`);
- record wall-clock time from spawn to JSON result,
  including any size-refusal retry,
  and choose the deadline from the measured spread with the margin stated beside the number,
  as rule `LQM` requires.

The number was set on 2026-12-20 from five Fable reads at `xhigh` of recorded long conversations:
176.5 s,
199.6 s,
322.2 s and 332.4 s,
with no order by input size,
because a review's time follows how long the reviewer thinks.
The deadline is twice the longest,
664.8 s
(record fact,
`doc/handover/claude-code-mcp-advisor-grilling-evidence/measurements-of-the-reviewer-on-recorded-long-sessions.md`;
the margin's reason stands beside `ADVISOR_CALL_DEADLINE_MS` in
`package/advisor/claude-code-mcp/src/index.ts`).
The outer bounds are Claude Code's:
its MCP page gives a stdio call with no progress thirty minutes,
and a per-server `timeout` field caps a whole call (record fact,
interview record).
Automatic backgrounding does not shorten a call:
under Q28 a main-conversation call moves to a background task after one minute,
a call from code in Code Mode still waits up to ten minutes,
and headless or subagent calls never move (record fact,
Claude Code's MCP page quoted in the interview record).
The server's deadline must stay below whatever per-server `timeout` the owner registers
(proposal).

## Verification at the user boundary

Rules `VUB`,
`VB1` and `THR` in `AGENTS.md` govern the checks.

Built-artifact checks (proposal,
following `package/search-fetch/mcp` and `package/mcp/mvm`):
unit tests drive the built `dist/final/node/index.mjs` through its dispatch surface,
covering tool listing and the `_meta` field,
argument validation for the optional `question`,
settings parsing,
recursion refusal,
handle-not-received,
the direct-call toolUseId wait and its partial trailing-line fixture,
the Code Mode path,
parent-ordered conversation reconstruction,
`queue-operation` and `api-request` records,
parser fixtures over every named record kind,
Q21 compaction boundaries,
Q22 thinking,
Q26 whole-message cuts and marker and last-line notice,
the size-refusal resend,
model fallback and answer exhaustion,
the Q20 ledger line,
concurrent calls each getting their own reviewer run,
cancellation,
and a session file that cannot be read.
A test suite for the parser covers both dialects,
tail edge cases,
partial first row,
unknown kinds and the cost-dismissal reader,
including characterization fixtures for user rows and non-assistant rows (proposal,
answering review finding 8).
Tool results longer than 2,000 characters keep their tails (proposal,
from the truncation precedent).
`pants` tasks run each package's tests and lint;
a package is complete only with its README,
zero lint errors and passing tests over every exported path (rule `PKG`).

At the user boundary (rules `VUB` and `VB1`),
after building and registering the server:
in a throwaway `HOME` with copy-made Claude Code settings and a throwaway project folder,
register the built entry at user scope as `package/mcp/mvm` and `package/search-fetch/mcp` are registered (settled,
Q25),
with the permission rule in the user settings that lets headless sessions call it (settled,
Q25).
Run real `claude` sessions with that profile through the turns before the reported problem:
a headless session that calls `mcp__advisor__advisor` before committing to an approach,
on a recurring error,
and before declaring the task done.
Check the returned text and its last line against the real session's own conversation,
including a call on a compacted session,
a call from a script in Code Mode,
a subagent call and a call whose conversation cannot be traced to a file (Q23 expects a refusal with the reason),
and a call with the first model configured to fail so the fallback answer names both models,
and a review cut by Q26 whose last line says so.
Also check a call made under the recursion marker is refused,
a call with the tool disabled is refused,
and two calls at once each start their own reviewer run (Q29).
Run a reviewer with and without `CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1` and read its tool list to see
whether the built-in advisor is present (proposal,
answering review finding 7;
request captures measured `haiku` and `sonnet`,
leaving `fable` and `opus` open,
record fact,
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md`,
Questions 1 to 3).
Probe what the reviewer's prompt actually holds,
since the reviewer reported owner settings reaching it;
request captures on `haiku` measured each reported item and which candidate removed which
(record fact,
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md`,
Questions 1 and 2).
In an interactive session,
run a main-conversation call past one minute under Q28's threshold and observe it move to a
background task while the model carries on without a waiting sentence (settled,
Q30;
record fact:
headless sessions never background,
so this case needs an interactive session).
The first real-session check comes right after the server is built (see the tool contract's
"How the server connects to Claude Code");
a failure there goes to the owner's choice between staying modern-only and serving both eras.
Trigger the real host connection rather than only importing the handler;
check responses,
not server startup,
and read the tool list to see whether the tool arrives without a tool search.
`claude mcp list` and `claude mcp get` may report a modern-only server as failed because of
Claude Code's protocol negotiation gate
(`package/mcp/stdio/README.md` and `doc/troubleshooting/claude-code-mcp-protocol-negotiation.md`),
so a healthy check drives the host session itself.

Every state-changing check uses disposable fixtures,
a temporary `HOME` and a throwaway project folder,
never the owner's real sessions,
settings or profile (rule `THR`).
Rejected cases get their own fixtures:
a malformed settings file,
a missing session file,
a missing toolUseId,
a call that cannot be traced to a file,
and the recursion marker.
Only after those checks pass does the owner's user settings get `CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1`,
plus the Q25 permission rule
and Q28's `CLAUDE_CODE_MCP_AUTO_BACKGROUND_MS` setting;
that replacement is then rechecked in the same throwaway way if possible (proposal).

Q27 allowed the Fable reviewer on Fable and its Opus fallback,
beside the rules against Opus and Fable subagents (settled,
Q27,
"Allowed,
and name the exception (Recommended)"),
and `doc/planning/claude-subagent-model-restrictions.md` carries the sentence (settled,
Q27).
Q31 settled what the owner's user settings carry (settled,
Q31,
"An allow sentence in autoMode"):
one sentence in `autoMode.allow`,
the sentence the owner saw:

> Starting claude -p on Fable or Opus is allowed when the run is the advisor MCP server's reviewer,
> or a measurement of it that the owner asked for.

The sentence was added to the owner's user settings on 2026-12-20T10:30:02-05:00,
and `jq` read it back as the last entry of `autoMode.allow` (record fact,
Q31 in the interview record).
Q28's Code Mode limit and the background consequence were told to the owner with Q30 (record fact).

## Unknowns and their probes

Each item states what is unknown and the probe that settles it.
The reviewer-run and calling-session probes
(`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md`
and `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md`)
answered the Code Mode,
compaction,
output-limit,
Fable-caller,
subagent,
no-session-persistence,
permission-rule and reviewer-prompt and tool-list items;
what remains is listed here.
All probes run in throwaway profiles and with sessions created for the purpose (rule `THR`).

- Several scripts running at once in Code Mode,
  and a subagent calling from a script:
  probe six did not run scripts side by side,
  and whether a script's call can be attributed to one script is open
  (record fact,
  `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md`,
  Probe six).
  Probe:
  a throwaway interactive Code Mode session with several scripts at once and a subagent calling
  from a script,
  recording each call's `_meta`,
  the session file's records and the server's observation.
- More than one run of the probes not repeated:
  the calling-session subagent and record-kind probes and the reviewer's Question 1 and Question 4
  probes were repeated,
  and reproduced structure while model-chosen content,
  optional records and costs differed;
  the spread of the other probes remains unmeasured (rule `QNB`,
  record fact,
  `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md`,
  Question 8,
  and
  `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md`,
  Question 7).
  Probe:
  repeat each probe and record the spread.
- A session near the reviewer's context limit:
  how the whole-message cut,
  the marker,
  the size refusal,
  the resend and `modelUsage` behave.
  Probe four measured a nine-megabyte input refused with "Prompt is too long" and no sizes,
  and the reviewer probes measured output limits rather than a near-limit input
  (record fact,
  `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md`,
  Question 5).
  Probe:
  construct sessions of increasing size and run the reviewer command;
  read the JSON result's `modelUsage` and any refusal text,
  and record the shape of each.
- A real plan-limit refusal was measured on 2026-12-20:
  `terminal_reason` `api_error`,
  `api_error` `usage_limit_reached`,
  `api_error_status` 429,
  and a result text that names a reset time
  (record fact,
  `doc/handover/claude-code-mcp-advisor-grilling-evidence/measurements-of-the-reviewer-on-recorded-long-sessions.md`,
  "The plan-limit refusal");
  the server asks the next model of its list on it.
  Before that,
  no real refusal had been produced;
  local endpoint stand-ins produced a simulated 529 that fell back after retries and a simulated
  429 that did not fall back within its configured retries,
  with standard error empty,
  no reason in JSON,
  and only the debug file recording the errors
  (record fact,
  `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md`,
  Question 6).
  The server does not use `--fallback-model`,
  so whether that flag acts on it stays unprobed and no longer matters to the design.
- The threshold at which an output limit cuts an answer,
  and why a run at 1024 reported completion with a result that began mid-sentence:
  probes measured the error shape at 64 and 256 and the completion-flagged mid-sentence result at
  1024
  (record fact,
  `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md`,
  Question 5).
  Probe:
  runs at limits between those values,
  recording terminal fields and text.
- Which flags or variables keep the remaining owner settings out of the reviewer's prompt,
  and the reviewer tool list on `fable` and `opus`:
  request captures with `haiku` measured that `CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1` removes only the
  advisor tool and guidance,
  that `--setting-sources` with an empty,
  `project` or `local` list removes the advisor tool and guidance,
  the auto-mode rules and the additional working folder while leaving the email address,
  environment block and SDK line,
  and that `--exclude-dynamic-system-prompt-sections` and a minimal environment remove none
  (record fact,
  `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md`,
  Questions 1 and 2).
  Request captures on `haiku` and `sonnet` measured the built-in advisor tool present without the
  variable and gone with it,
  while the `stream-json` init event's `tools` field was empty even when the request carried the
  tool (record fact,
  `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md`,
  Questions 1 and 3).
  Probe:
  request captures with `fable` and `opus` in both states,
  inherited `CLAUDE` session,
  socket and token variables,
  and the recursion guard's marker variable,
  and candidate flags for the email address,
  environment block and SDK line.
- The reviewer's working folder without `--safe-mode` and through `CLAUDE_PROJECT_DIR`:
  request captures under `--safe-mode` in a throwaway Git folder holding `CLAUDE.md` showed the
  file's text did not reach the request,
  and only the working-directory and git-repository environment lines differed between empty and
  Git folders;
  input token totals did not distinguish the folders at that resolution
  (record fact,
  `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md`,
  Questions 4 and 7).
  Probe:
  run the reviewer in a throwaway project folder with `CLAUDE.md` without `--safe-mode`,
  and in the folder the server passes through `CLAUDE_PROJECT_DIR`.
- The remaining items the reviewer reported about the serialized text:
  `[thinking]` instead of thinking text,
  and skill bodies and system reminders appearing as owner text;
  the conversation layer held the owner's mid-turn messages and question answers,
  and an attachment reaches the model only when rendered
  (record fact,
  `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md`,
  "The record shapes of an interactive Code Mode session").
  Probe:
  a throwaway session containing each remaining shape,
  inspect its records and the serialized text from the parser.
- Parser record questions still open:
  the full schema of every record kind,
  whether the missing `api-request` tail blobs are omitted on purpose or written elsewhere,
  whether the worker's last request can be rebuilt from conversation records instead,
  the meaning of `isVisibleInTranscriptOnly` for the request,
  and where the kept messages sit among the attachments after the summary
  (record fact,
  `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md`,
  "Planning statements these runs confirm,
  contradict or leave open",
  and
  `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md`,
  "What a compaction leaves in an interactive session file").
  Probe:
  parser fixtures over the interactive session records and a comparison with the first request
  after a compaction.
- Project instructions:
  the session file records them in an `attachment` of type `instructions` and in an
  `api-request-blob` system prompt message,
  and the first request after a compaction wrote them again
  (record fact,
  `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md`,
  Question 4,
  and
  `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md`,
  "What the session's own request log shows").
  Whether the serialized text takes them from that attachment or the server reads project files
  itself remains open (proposal).
- A session id made stale by a resume inside one process:
  probes seven and eight measured `/clear`,
  once and twice,
  after which the environment's id names a cleared conversation and each newer file carries that id as `session_id`
  (record fact,
  `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md`,
  Probes seven and eight).
  Probe:
  a throwaway interactive session in a profile of its own that resumes another conversation,
  calls the tool,
  and records which file holds the call and what that file says of the process.
- A deeper subagent or several subagents,
  and whether a subagent's own conversation file always contains the whole conversation the owner
  chose to review:
  the calling-session subagent probe left these open
  (record fact,
  `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md`,
  Question 1 and "Planning statements these runs confirm,
  contradict or leave open").
  Probe:
  a throwaway session with a deeper subagent and with several subagents calling the tool,
  recording each file layout and content.
- The MCP protocol connection:
  `package/mcp/stdio/README.md` records that Claude Code's in-session connection probes
  `server/discover` first and that `claude mcp get` and `claude mcp list` send `initialize` only,
  while the troubleshooting record documents the remote gate and its default-off legacy path
  (record fact).
  A headless session given only the built `search-fetch` server,
  which sits on the same library,
  listed both of its tools on 2026-12-20 (record fact,
  probe five).
  Probe:
  right after the server is built,
  register it in a throwaway profile and run a real session calling the tool;
  if that check fails,
  the owner chooses between staying modern-only and serving both eras
  (`doc/troubleshooting/claude-code-mcp-protocol-negotiation.md`,
  "Verified workarounds").
- The deadline and reviewer effort:
  measured over recorded long sessions before any number ships (settled,
  Q12;
  measurement pending for effort).
  Probe:
  the measurement plan under "The deadline".
- A cost cap:
  no decision exists;
  the probes' `--max-budget-usd` was probe-only.
  This is an owner question,
  not a probe.

## Order of work

This order is a proposal.
Each step has one check that shows it done (rule `TKP`),
and the probes that do not need the built server come before the parser and server whose shapes they decide (proposal,
answering review finding 5).
The status of each step on 2026-12-20 is recorded in
`doc/handover/claude-code-mcp-advisor-grilling.md`,
"Work underway":
steps 1 to 8 are done;
step 10 has run but for two calls at the same moment from a real session;
step 9 has set the deadline and kept the effort,
with five of the seven runs the owner chose answered;
steps 11 and 12 are done;
probes still owed are a session id made stale by a resume
and several scripts at once in Code Mode.

1.  Probe a call made from a script in an interactive Code Mode session:
    what `_meta` carries,
    which records hold it,
    when its record lands,
    and whether the call can be traced to a file.
    Check:
    the probe record answers those questions for a script call,
    and the design under "Finding the calling conversation" is updated before building.
    Status:
    landed on main (`doc/handover/claude-code-mcp-advisor-grilling.md`,
    "Work underway").
2.  Run the environment and record-shape probes that do not need the built server:
    compacted and near-limit sessions,
    parent-order and attachment / `queue-operation` / `api-request` / `api-request-blob` records,
    subagent and `tool-results` folder layouts,
    project instructions,
    plan-limit refusal and output-limit cut,
    reviewer prompt leak and reviewer tool list with and without `CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1`,
    Fable caller,
    stale session id,
    `--no-session-persistence`,
    permission rule,
    reviewer working folder,
    and the repeat runs.
    Check:
    each probe has a recorded answer that supplies the fixtures for the parser and the shapes for the server.
    Status:
    landed on main,
    in `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md`
    and
    `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md`
    (`doc/handover/claude-code-mcp-advisor-grilling.md`,
    "Work underway").
3.  Add characterization tests that pin the cost-dismissal reader's present output,
    including user-row and non-assistant fixtures (proposal,
    answering review finding 8).
    Check:
    the new tests pass against the current reader before any move.
    Status:
    landed on main (`doc/handover/claude-code-mcp-advisor-grilling.md`,
    "Work underway").
4.  Move the three advisor packages into `package/advisor` and split `reviewer-prompt` and
    `evidence-size` out of the core,
    updating every place in the move ledger together,
    including the owner-approved Pi and DSH host settings,
    and keeping the Pi core's evidence-size behavior unchanged with its characterization test.
    Check:
    the family's and consumers' build,
    type and unit tests pass,
    the new packages' import paths reach no Pi type as listed under "Pieces split out of the advisor core",
    the hidden-aware search finds no old path or name outside noted records,
    `pnpm install --lockfile-only` has run,
    generated files are regenerated,
    and a Pi session and a DSH session load the advisor from the new paths.
    Status:
    landed on main,
    the move and the split,
    and the owner's Pi and DSH settings moved with the packages;
    DSH resolves the adapter from its new path and skips it,
    with every DSH plugin of this repository,
    as incompatible with the installed DSH version
    (`doc/handover/claude-code-mcp-advisor-grilling.md`,
    "Work underway").
5.  Build `package/claude-code-plugin/session-transcript` from the fixtures of steps 1 and 2,
    with the named record kinds,
    parent-ordered conversation,
    `subagents` and `tool-results` folders,
    and `queue-operation`,
    use `api-request` and `api-request-blob` only as a check because the probes found the log
    incomplete and unable to rebuild the last request
    (record fact,
    `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md`,
    "What the session's own request log shows"),
    and move the cost-dismissal reader's overlapping code onto it while keeping its pinned output.
    Check:
    the parser's,
    cost-dismissal reader's and other inventory readers' tests pass over both dialects,
    tail edge cases,
    compaction,
    thinking,
    user-row and non-assistant fixtures,
    unknown kinds and a partial first row.
    Status:
    done.
    The conversation layer was mended against a real interactive session and agrees with that session's
    request log at three requests;
    it reads from the end of a file,
    because real session files reach gigabytes;
    the cost-dismissal reader reads through the parser;
    and the comparison with the request log is a command of the package
    (record fact,
    `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md`,
    "The mended parser against the request log" and
    "The conversation layer reading from the end of real files")
    (`doc/handover/claude-code-mcp-advisor-grilling.md`,
    "Work underway").
6.  Extend `@monochromatic-dev/mcp-stdio` with opt-in request `_meta` delivery and cancellation,
    an opt-in tool `_meta` field,
    and opt-in concurrent dispatch for this server (Q29),
    while the defaults keep the serial queue and finish-on-cancel for existing servers;
    or record why the design does without any of these.
    Check:
    the library's own tests drive the opt-in cases,
    and the suites of `package/mcp/mvm` and `package/search-fetch/mcp` still pass with the defaults.
    Status:
    landed on main;
    a tool can carry `_meta`,
    `receivesRequestMeta` delivers the request's `_meta`,
    `receivesAbortSignal` delivers a signal aborted by a cancel,
    and `runsConcurrently` starts calls as they arrive
    (`doc/handover/claude-code-mcp-advisor-grilling.md`,
    "Work underway").
7.  Build `package/advisor/claude-code-mcp`:
    settings reader,
    conversation finder for both the measured direct path and the probed Code Mode path,
    parser composition and data-format serialization,
    Q26 whole-message cutting,
    reviewer spawn boundary with the reviewer environment variable,
    model fallback,
    result formatting,
    Q20 ledger writer,
    and recursion guard.
    Check:
    its built-artifact tests cover every branch and pass.
    Status:
    done.
    The finder opens only session files changed in the two minutes before the call and reads their ends,
    and takes a file as the calling process's when its records carry the environment's id as `session_id`;
    the reviewer runs with `--setting-sources` given an empty list and the variable that turns the built-in
    advisor off,
    and the server drives the fallback itself;
    a ten-minute deadline stands in the program as a placeholder that step nine replaces
    (`doc/handover/claude-code-mcp-advisor-grilling.md`,
    "Work underway").
8.  Run the real-session connection check right after the server is built:
    register the built modern-only server in a throwaway profile and call its tool from a real
    Claude Code session (proposal,
    answering review finding 2).
    Check:
    the session connects and the tool answers;
    if it fails,
    stop and put the owner's choice between staying modern-only and serving both eras
    (`doc/troubleshooting/claude-code-mcp-protocol-negotiation.md`,
    "Verified workarounds") to the owner before continuing.
    Status:
    done.
    A real headless session connected to the built server and the tool answered
    (record fact,
    `doc/handover/claude-code-mcp-advisor-grilling-evidence/the-built-server-called-from-real-sessions.txt`).
    The server was given to the session with `--mcp-config` under the owner's own login,
    not in a throwaway profile,
    because a throwaway home would need a copy of the owner's login.
9.  Measure the deadline and reviewer effort over recorded long sessions.
    Check:
    the measurement record states the spread,
    the chosen deadline with its margin and the effort level,
    or the values stay unset and the open owner question is recorded.
    Status:
    done.
    The deadline is twice the longest measured call,
    664.8 s,
    and the effort stays `xhigh`:
    the one comparison of efforts decides nothing,
    because the plan's Fable limit refused the repeats that would have measured the spread
    (record fact,
    `doc/handover/claude-code-mcp-advisor-grilling-evidence/`
    `measurements-of-the-reviewer-on-recorded-long-sessions.md`).
10. Verify the built server at the user boundary in a throwaway profile,
    registered at user scope with the permission rule,
    through real sessions:
    three decision points,
    fallback and cut answer,
    subagent and untraceable call,
    Code Mode call,
    cancellation,
    concurrency,
    recursion refusal,
    disabled refusal,
    unreadable session,
    and an interactive main-conversation call past one minute under Q28's threshold
    (observing Q30's no waiting sentence).
    Check:
    each case's recorded output and last line match the design,
    the Q20 ledger lines match the calls,
    and `claude mcp get` is not used as the pass criterion.
11. Apply replacement and the owner's settings:
    on the owner's confirmation after step 10 passes,
    add `CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1`,
    the Q25 permission rule
    and Q28's `CLAUDE_CODE_MCP_AUTO_BACKGROUND_MS` setting to the owner's user settings
    (proposal that the session edits and shows them);
    recheck that the built-in advisor is gone and the new tool answers.
    Check:
    a real session lists no built-in advisor and a call to the new tool returns its advice with the last line.
    Status:
    done on 2026-12-20,
    on the owner's word (Q44);
    a new headless session listed only the new tool and its call was answered
    (`doc/handover/claude-code-mcp-advisor-grilling.md`,
    "Work underway").
12. Finish package documentation and the repository checks.
    Check:
    each new or moved package has its README,
    `//:check.files` passes,
    and the affected docs name the new paths.
    Status:
    done on 2026-12-20;
    five troubleshooting docs record the Claude Code behaviors this work diagnosed
    (`doc/handover/claude-code-mcp-advisor-grilling.md`,
    "Work underway").

## Review findings and how this revision answers them

This section lists the independent review's findings in its order and
says what changed in this document for each (the review is
[`doc/planning/claude-code-mcp-advisor-independent-review.md`](claude-code-mcp-advisor-independent-review.md)).

1.  The package move breaks the live Pi and DSH advisors:
    the move ledger now names the owner's Pi and DSH host settings and their old paths and names,
    the coordinated owner-approved host-config step,
    the hidden-aware search,
    and the check that a Pi session and a DSH session load the advisor from the new paths
    (under "The move of the advisor packages" and step 4 under "Order of work").
2.  The server is modern-only while probes used legacy-handshake servers:
    "How the server connects to Claude Code" states what `package/mcp/stdio/README.md` records for
    the in-session path and `claude mcp get`,
    states the remote gate and the two workarounds,
    adds a real-session check right after the server is built,
    and leaves a failed check as the owner's choice.
3.  Q28 backgrounding defeats Q11 decision-point gating:
    "A review in the background against the three decision points" states the tension as the owner
    accepted it (settled,
    Q30,
    "One minute,
    no waiting sentence"),
    proposes no waiting wording,
    and adds an interactive verification case (headless cannot show it).
4.  `mcp-stdio` extensions risk existing servers:
    "The tool contract" makes every library extension opt-in and preserves serial and finish-on-cancel defaults,
    and the order step runs the suites of the servers that already use the library.
5.  Parser and finder built before shape probes:
    "Order of work" now runs the probes that do not need the built server before the parser and server,
    with their fixtures required by the parser step's check.
6.  Interactive-session environment claim:
    step 1 under "One call" and the starting-reviewer section now cite the interactive session's measured `CLAUDECODE`,
    `CLAUDE_CODE_SESSION_ID` and `CLAUDE_PROJECT_DIR` names
    from the record's weighed section and `probe-four-what-the-server-recorded.txt`.
7.  Built-in-advisor attachment rests on a self-report:
    "Starting the reviewer" separates the reviewer's own report,
    the stderr line from a run shaped like a reviewer's,
    and probe four's first run;
    request captures on `haiku` and `sonnet` measured the built-in advisor tool and guidance
    present without `CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1` and gone with it,
    leaving `fable` and `opus` open (record fact,
    `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md`,
    Questions 1 to 3).
8.  Cost-dismissal reader is not assistant-only:
    the parser section now describes the source's role-less `.thinking` and `.text` collection,
    user rows included,
    puts user-row and non-assistant characterization tests before the move,
    and leaves role-less collection as its own decision.
9.  Move check skips hidden directories:
    the search commands now pass `--hidden` with `.git` excluded,
    and the check uses them.
10. toolUseId confirmation can match a partial record:
    the confirmation now needs a complete,
    parseable `assistant` record holding the toolUseId,
    ignores a partial trailing line,
    and a parser fixture covers it.
11. Evidence-size split and Pi core behavior:
    the list of functions moving unchanged is in "When the text is too large";
    the Pi core's character-level behavior is preserved with a characterization test;
    Q26's whole-message cutter is new code only the MCP server calls and builds on the existing whole-part removal.
12. JSON timing claim cites a source without timing fields:
    the JSON flag bullet now states that `probe-two-server-source.txt` captured no JSON timing and
    measured wall time itself,
    and cites `long-conversation-review-by-fable-result.txt` for `duration_ms`,
    `duration_api_ms` and `ttft_ms`;
    the deadline section cites the same file.
13. Reader inventory misses stop-reminder and statusline readers:
    the parser section now carries an inventory of Claude Code session-file readers including
    `continuation-depth.ts` with `transcript-batches.ts` and the statusline usage and activity modules,
    and puts each move or scope-out in the consolidation decision.
14. Pi guidance text must not become Claude Code guidance:
    `MAIN_MODEL_GUIDANCE_PREFIX` belongs to the Pi adapter and moves there (proposal),
    while the Claude Code tool description and MCP instructions are their own text;
    the split section states it.

## Who did what and what remains open

The interview and its probes were done by the Claude Code session that held the interview
(Fable 5.2) on 2026-12-20.
The reviewer-run and calling-session probes were done by Pi runs on 2026-12-20
(`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md`
and `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md`),
and the interactive session records are in
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md`.
No one has checked them,
as the records state.
The owner's answers are quoted in the interview record.
A Qwen 4 Max reviewer read the design through Pi as Q17 decided
([the review](claude-code-mcp-advisor-independent-review.md));
the interviewing session weighed its findings in the interview record,
and no one has checked the review.
The handover records under
`doc/handover/claude-code-mcp-advisor-grilling.md`,
"Work underway",
that the move of the advisor packages landed on main with the owner's Pi and DSH settings,
that the split and the parser's record layer run on their branches,
that the `@monochromatic-dev/mcp-stdio` extensions landed,
and that steps 7 to 12 have not started;
no advisor server has been built or registered yet.
One setting was changed:
the Q31 sentence is in the owner's user settings.

This planning document was written by a Pi run on 2026-12-20 from those records,
revised for the sixth round,
probe four and the other facts the record now holds,
revised again to answer the review,
and revised 2026-12-20T12:20:40-05:00 to take in the reviewer-run and calling-session probes,
the interactive session records and the handover's "Work underway",
with the tree searches and source reads listed in its steps.

The folder named `~` in the repository root stays (settled,
Q32,
"This is one of Claude Code's auto created sentinel files.
We have no choice but to deal with it.");
no cleanup removes it.

What remains open
(record fact,
`doc/handover/claude-code-mcp-advisor-grilling.md`,
"Work underway",
and the probe records cited under "Unknowns and their probes"):

- every probe still listed under "Unknowns and their probes",
  the real-session connection check,
  and the reviewer tool-list check on `fable` and `opus`;
- the measurement Q12 requires before a deadline or effort number ships;
- the owner's choices on open design items named above:
  the settings key names and file name,
  a cost cap,
  the Q26 message-cut algorithm details,
  whether the Codex dialect or the reader inventory's modules move onto the parser,
  and every proposal of the session that the owner has not decided.

[built-in-advisor-ends]: https://code.claude.com/docs/en/advisor#:~:text=turns%20off%20on%20these%20dates
[probe-record]: ../handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md
[protocol-negotiation]: ../troubleshooting/claude-code-mcp-protocol-negotiation.md
bash-output-filter:
output passed the filter's 120000-byte bound,
forwarding 10165 bytes after it unfiltered
