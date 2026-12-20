# @monochromatic-dev/advisor-claude-code-mcp

The reviewer process boundary, the calling-conversation finder, the settings reader, the call ledger
and the writer of the text the reviewer reads, of the Claude Code advisor MCP server.

The package starts `claude -p` for one model,
writes a text on its standard input,
reads the JSON result the run prints,
and asks each model of an ordered list in turn until one answers.
It also finds which Claude Code session file holds the conversation that made one MCP tool call
and the record that conversation ends at,
reads the owner's global settings file,
and appends one line per call to the call ledger.
It also writes the conversation as the text the reviewer reads.
The MCP tool is a later piece and is not in this package.

## Status

Unapproved and non-final.

The runs that wrote this package wrote its code,
build,
unit tests,
types and lint,
and checked the reviewer boundary with the stand-in described under "Tests"
and the settings and ledger with disposable homes.
No independent review has read it,
and no test starts the real `claude`;
checking the built package against the real `claude` is the coordinating session's later step.
A separate run added the calling-conversation finder and its tests;
the finder's fixtures are hand-written from the probe records and no test runs Claude Code against it.
The finder's records come from the probe records named under "Finding the calling conversation"
and no independent review has read them.

## What one call does

`runReviewer` takes the text,
the ordered model list,
the folder to run in,
an optional effort level,
an `AbortSignal`,
an absolute deadline shared by every attempt,
and optional executable and base environment overrides for tests.

For each model in order it starts the executable without a shell,
with the calling folder as its working directory and these arguments:

```sh
# reviewer arguments built by src/reviewer-environment.ts
--print --model <model> --setting-sources '' \
  --system-prompt <ADVISOR_SYSTEM_PROMPT> --tools '' --safe-mode \
  --strict-mcp-config --no-session-persistence --output-format json \
  [--effort <level>]
```

The flag set comes from `doc/planning/claude-code-mcp-advisor.md`,
"Starting the reviewer" and "Model choice, fallback and the answer text",
and from the request captures in
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md`:
the probe record measured that `--setting-sources ''` removes the owner's auto-mode rules and additional folder,
and that the built-in advisor is removed by the environment variable below.
`--fallback-model`, `--max-budget-usd`, `--bare` and resume flags are never passed;
the server drives the ordered fallback itself so it can name why an earlier model did not answer,
and no cost cap or deadline number is decided yet.

The reviewer's environment is built from the base environment,
with every inherited variable whose name starts with `CLAUDE` removed
(probe four measured a run with every Claude variable removed answering normally),
then with:

- `CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1`, which the probe record measured removing the built-in `advisor` tool and guidance from a reviewer request;
- `MONOCHROMATIC_DEV_ADVISOR_REVIEWER_RUN=1`, the exported recursion-guard marker whose exact name is this package's choice.

The text is written to standard input with backpressure and no shell,
so quotes,
newlines and option-like words stay text,
and an input larger than a pipe buffer arrives whole.

## Outcomes and fallback

Each attempt is classified from the fields a real `claude -p --output-format json` result printed,
as recorded in `doc/handover/claude-code-mcp-advisor-grilling-evidence/`:

- an answer: `is_error: false`, a non-blank string `result` and a `modelUsage` object naming one model (real runs, `long-conversation-review-by-fable-result.txt` and probe record question six);
- input too large: `terminal_reason: blocking_limit` with `result: "Prompt is too long"` (real run, probe record "What Claude Code gives the server"); this returns at once as `status: 'input-too-large'` because cutting the text is the caller's job, not a reason to ask the next model;
- an answer cut at the output limit: `api_error: max_output_tokens` or `stop_reason: max_tokens` (real run, probe record question five);
- an empty answer: a blank `result` string (a stand-in boundary fixture);
- output that is not the expected JSON: malformed stdout or a JSON result missing its required fields (stand-in fixtures);
- an error result: `is_error: true` after the two cases above (rate-limit fields copied from the probe's local-endpoint stand-in in question six);
- a failed start: the process never spawned (Node spawn error);
- a run that outlived the shared deadline, or a cancelled call: the runner sends `SIGKILL` to the detached reviewer process group and waits for the process to close.

An answer returns `status: 'answered'` with the answer,
the reported model name from `modelUsage`,
the requested model,
why each earlier model did not answer,
and every attempt with its token counts and timing.
Every other model failure asks the next model in the list.
When no model answers,
or on cancellation or the shared deadline,
`runReviewer` throws `AdvisorReviewerError` carrying `kind` and every `attempts` entry.

## Settings

The settings live in one global file at
`~/.config/monochromatic-dev/advisor/claude-code.jsonc`,
or under an absolute `XDG_CONFIG_HOME` in `monochromatic-dev/advisor/claude-code.jsonc`.
There is no project file.

`readAdvisorSettings` returns the defaults when the file is absent:
`enabled` is `true` and `reviewerModels` is `["fable", "opus"]`.
A present file is JSON with comments and trailing commas and holds only these keys:

- `enabled`: `true` or `false`;
- `reviewerModels`: an ordered list of one or more non-empty model names, each tried in turn until one answers.

`parseAdvisorSettings` checks text directly.
A file that does not parse,
a file whose root is not an object,
an unknown key,
a wrong type,
an empty `reviewerModels` list,
or a model entry that is not a non-empty string throws `AdvisorSettingsError`.
Its message names the file,
the key at fault and the valid values,
and its `filePath` and optional `key` fields carry the same facts.

## Call ledger

Every call appends one line to
`~/.local/state/monochromatic-dev/advisor/calls.jsonl`,
or under an absolute `XDG_STATE_HOME` in `monochromatic-dev/advisor/calls.jsonl`.
The writer creates the folder when it is absent.
Each line is a JSON object with:

- `time`: ISO 8601 finish time, defaulting to the moment of writing;
- `sessionId` and `toolCallId`: the calling session and tool call identifiers;
- `model`: the model that answered, when one did;
- `fallbackReason`: why an earlier model did not answer, when one failed;
- `serializedTextBytes`: size of the serialized text in UTF-8 bytes;
- `tokens`: total tokens the call used;
- `seconds`: wall-clock seconds the call took;
- `outcome`: how the call ended.

A line holds neither the conversation nor the advice.
`appendAdvisorLedgerEntry` opens the ledger in append mode and writes one line and its newline in one write,
so writers run side by side without a lock and their lines do not interleave.
A process that dies mid-write can leave a torn last line;
`readAdvisorLedger` skips it,
logs a warning and reports `skippedTornLastLine`,
and the next writer starts its line on a fresh line so earlier complete lines stay readable.
Other malformed complete lines are logged and skipped so one damaged line leaves its neighbors readable.

## Finding the calling conversation

`findCallingConversation` answers which Claude Code session file holds the conversation
that made one MCP tool call and at which assistant record that conversation ends.
Its inputs are what an MCP server knows when its tool is called:

- `sessionId`: the value of `CLAUDE_CODE_SESSION_ID`;
- `projectFolder`: the caller's project folder from `CLAUDE_PROJECT_DIR`, or the server's working folder;
- `toolUseId`: the value of `_meta['claudecode/toolUseId']` from the `tools/call` request;
- optional `homeFolder` (defaulting to the runtime's home folder), `logger`, `waitLimitMs` and `pollIntervalMs`.

The project folder is resolved to an absolute path
and its session folder sits under `<homeFolder>/.claude/projects`,
named with every character outside ASCII letters and digits replaced by a hyphen,
as `doc/handover/claude-code-mcp-advisor-grilling-evidence/probe-seven-server-source.txt` measured.
Candidate root session files in that folder are the file named `<sessionId>.jsonl`
and every other `.jsonl` file whose records carry `sessionId`
as their top-level `session_id` field.
Choosing among files reads only each file's metadata, one look per file.
A file whose modification time is older than `CALLING_CONVERSATION_RECENT_FILE_WINDOW_MS` (120000 ms, two minutes)
is never opened.
That window is sized from the measured run of 2026-12-20:
a real project's session folder held 170 files of about 18 GB together,
the largest 6.7 GB,
and two of those files had changed in the two minutes before the finder ran,
while the live call's record appears between 11 ms and about one second into the call.
The environment-named file is a candidate by its name.
For each other recent file the finder reads the end of the file
to see whether a record carries `sessionId` as `session_id`,
going further back only while no record states a `session_id`.
The file written last by modification time is tried first;
equal times fall back to path order.
The finder does not rely on `derived-from` records:
probe eight measured that after a second `/clear` the new file's `derived-from` names only the file before it,
while its `assistant`, `user` and `attachment` records still carry the calling process's id as `session_id`.

File content is read from its end through `readSessionTranscript` with `tailBytes`.
The first window is `CALLING_CONVERSATION_TAIL_WINDOW_BYTES` (262144 bytes, 256 KiB),
the same last-262144-byte window the cost-dismissal reader uses;
the measured example assistant records in
`doc/handover/claude-code-mcp-advisor-grilling-evidence/shapes-of-the-records-in-an-interactive-code-mode-session.txt`
carry strings at most 3,784 characters long.
When the answer is absent the window doubles until it covers the whole file or reaches
`CALLING_CONVERSATION_TAIL_SEARCH_LIMIT_BYTES` (4194304 bytes, 4 MiB).
That bound is sized from the measured workload:
one file was 6.7 GB and a whole-file read exhausted a four-gigabyte heap after 24 seconds,
the longest string in the measured example records is 51,099 characters,
and the measured example assistant records carry strings under four thousand characters.
A record larger than the first window is found when a larger window reaches it.
When a search stops at the bound before the start of a file,
the refusal message says so and names the file and the bytes read;
when membership of a recent file cannot be decided within the bound,
the finder refuses with `session-file-search-bound-reached`.
The cache keeps each file's last tail window by size and modification time.

For a direct model call (`toolUseId` not starting `repl_`),
the finder looks for a complete assistant record whose `tool_use` or `server_tool_use` block holds `toolUseId`
from the end of each candidate root file first and then from the end of its recent direct `subagents` files in name order.
A subagent call is found in its own file under the selected root session's `subagents` folder,
as probe one and probe eight measured.
A subagent file older than the recent-file window is not opened.
A partial trailing line is ignored by the session-transcript reader, so it cannot match by substring.

The session file is still being written while the tool runs,
so the finder polls until the record exists,
bounded by `CALLING_CONVERSATION_WAIT_LIMIT_MS` (5000 ms)
with `CALLING_CONVERSATION_POLL_INTERVAL_MS` (25 ms).
The shipped wait bound is sized from the recorded measurements:
probe two saw the assistant record absent at 1 ms and present at 51 ms,
probe four saw it absent at 201 ms and present at 1005 ms,
probe one saw a subagent call's record absent at 54 ms and present at 202 ms,
and probe six saw a script's assistant record present at 11 ms.
Unchanged files are not reread; the reader caches a file's tail window by size and modification time.

For a call made from a script in Code Mode,
the request's `toolUseId` starts `repl_` and no record holds it while the call runs,
as probe six measured.
The finder selects the newest candidate root file (the file written last),
reads its newest `call-started` record from the end,
and waits for the complete assistant record holding that started call's `toolUseId`.
That assistant record is the model's message holding the script, and the conversation ends there.

The result carries `transcriptPath`, `endRecord`, `endRecordUuid` when the record has one,
`foundBy` (`call-record` or `newest-started-call`) and `foundIn` (`environment-named-file` or `environment-naming-file`,
naming the selected root file; a subagent transcript sits under that root session's `subagents` folder).

Refusals are `CallingConversationFinderError` instances with plain messages naming what was looked for and where
and one of these kinds:
`invalid-input`, `session-folder-not-found` (a session started with `--no-session-persistence` leaves no folder),
`session-folder-unreadable`, `session-file-not-found`, `session-file-search-bound-reached`,
`call-record-not-found`, `started-call-not-found` and `started-call-record-not-found`.
The finder also exports `CALLING_CONVERSATION_RECENT_FILE_WINDOW_MS`,
`CALLING_CONVERSATION_TAIL_WINDOW_BYTES` and `CALLING_CONVERSATION_TAIL_SEARCH_LIMIT_BYTES`
as the stated bounds.

What the finder does not cover:

- a resume inside one process, which the probe record did not measure;
- a subagent that calls the tool from a script, since the script path reads only the active root session file;
- several scripts running at once, since the newest `call-started` record cannot identify which script made the call;
- nested subagents or several subagent files holding the same tool-call id,
  where only direct `subagents` files are searched and the first in name order wins.

Second and later `/clear` commands in one process are covered through `session_id`,
because probe eight measured all cleared files carrying the calling process's id that way.

## Exports

- `readAdvisorSettings`, `parseAdvisorSettings`, `AdvisorSettingsError` and
  `DEFAULT_ADVISOR_SETTINGS` from `src/advisor-settings.ts`;
- `appendAdvisorLedgerEntry`, `readAdvisorLedger` and `AdvisorLedgerError`
  from `src/advisor-call-ledger.ts`;
- `advisorSettingsFilePath`, `advisorLedgerFilePath` and the
  `AdvisorUserPathOptions` type from `src/advisor-user-paths.ts`;
- the `AdvisorSettings`, `AdvisorLedgerEntry`, `AdvisorLedgerEntryInput`,
  `AdvisorLedgerRead` and `AppendAdvisorLedgerEntryOptions` types;
- `runReviewer` from `src/reviewer-run.ts`;
- `AdvisorReviewerError` from `src/reviewer-error.ts`;
- `reviewerArguments` and `reviewerEnvironment` from `src/reviewer-environment.ts`;
- `ADVISOR_REVIEWER_MARKER_VARIABLE`, `ADVISOR_REVIEWER_MARKER_VALUE`, `REVIEWER_DISABLE_ADVISOR_VARIABLE` and `REVIEWER_DISABLE_ADVISOR_VALUE` from `src/reviewer-environment.ts`;
- the result, attempt, usage, fallback, option and error-kind types from `src/reviewer-types.ts`;
- `findCallingConversation` from `src/find-calling-conversation.ts`;
- `CallingConversationFinderError` from `src/calling-conversation-error.ts`;
- `CALLING_CONVERSATION_WAIT_LIMIT_MS` and `CALLING_CONVERSATION_POLL_INTERVAL_MS` from `src/finding-call-record.ts`;
- the finder option, result, found-by, found-in and error-kind types from `src/calling-conversation-types.ts`.

## Tests

`src/reviewer-run.unit.test.ts` writes a made-up stand-in executable into a disposable folder for each test and drives the built package through it.
The stand-in records its arguments,
environment,
standard input,
working folder and process id,
then prints the result shape each case configures.
No test starts the real `claude`;
the real-result shapes are copied from the probe records and the stand-in itself makes no claim about real behavior.

The tests cover every listed outcome,
the exact arguments,
the environment added and removed,
a text larger than a pipe buffer,
a text of quotes,
newlines and option-like words,
a cancel that leaves no stand-in process behind,
a shared deadline,
and fallback across models.

`src/advisor-settings.unit.test.ts` and `src/advisor-call-ledger.unit.test.ts`
use a disposable home under the test scratch folder for every case.
They cover defaults when files are absent,
comments and trailing commas,
partial settings,
every refusal branch with the file and key named,
path resolution with and without absolute XDG folders,
ledger folder creation,
torn last line skipping and recovery,
malformed complete lines,
and two writer processes appending at once.

`src/find-calling-conversation.unit.test.ts` builds session folders by hand in a disposable home folder
from the record shapes in the probe records.
It covers a direct call found at once,
a direct call whose record appears after a wait,
a script call,
a subagent call,
a conversation after `/clear` where the environment names the stale file,
two files that both name the environment id where the one written last wins,
two clears whose `derived-from` record names only the previous file,
a half-written trailing line,
a complete record before a half-written trailing line,
a project folder whose special characters become hyphens,
a missing session folder,
a session folder without a tied file,
an unreadable session folder location,
an id no record ever holds,
the script refusals,
a record without a uuid,
and blank inputs.

## Validation

```sh
pants --no-pantsd export-codegen //package/advisor/claude-code-mcp:test.unit
pants --no-pantsd export-codegen //package/advisor/claude-code-mcp:lint
```

## Open

- The real `claude` check against the built package is the coordinating session's later step.
- Reviewer effort and the shipped deadline are still unmeasured.
- The MCP tool belongs to a later run.
- The finder does not cover a resume inside one process, a subagent calling from a script, several scripts at once,
  or nested and duplicate-call-id subagent files, as the section above states.

## Serializing the conversation for the reviewer

Unapproved and non-final.
Written and checked by one Pi run with no independent review.
The behavior claims below rest on unit tests over hand-written stand-in fixtures built from the parser README's kinds,
not on a real Claude Code session file.

`serializeConversation` takes what `readConversationContext` of
`@monochromatic-dev/claude-code-plugin-session-transcript/ts` returns,
an optional focus question,
and an optional frame nonce for a test.
It returns the opening,
the ordered items,
the closing,
and the nonce used.
It reads no file,
finds no conversation,
and starts no reviewer.

### Frames that conversation content cannot pass for

One random nonce in lowercase hexadecimal is made from random bytes for each serialized text,
and every frame line of that text carries it.
A test injects its own nonce for deterministic output;
an empty injected nonce throws `AdvisorSerializedConversationError` with kind `empty-frame-nonce`.
Every frame line begins with `<<< ADVISOR-SERIALIZED ` and ends with ` >>>`,
and carries `nonce=<JSON string>` followed by ordered JSON-encoded fields.
Metadata field values from session records are JSON encoded so a newline or control character cannot break a frame line.
Conversation message text and the focus question are left unescaped inside their frames,
so code, logs and control characters reach the reviewer as written.
Conversation content that holds the writer's labels, frame-shaped lines with another nonce,
or the cutter's marker text stays inside its own item frame and cannot pass for a frame of this text.

### Items and what each says

There is one framed item per parser message, in conversation order.
The item header states `what`, `kind`, and the provenance fields the parser gave:

- `user-message`: `what` is `owner's words` for a non-meta `human` origin,
  `harness text` for meta text,
  and `user-role text` for another origin; `from` and `isMeta` follow the parser's record-derived values.
- `attachment`: `what` is `harness text`, with `attachmentType`, `from`, `renderedRole` and `isMeta`;
  an absent optional field is written as `null`.
- `project-instructions`: `what` is `project instructions`, with `from`, `renderedRole` and `isMeta`.
- `compaction-summary`: `what` is `compaction summary`, with `from`.
- `model-thinking`: `what` is `model thinking`.
- `model-text`: `what` is `model text`.
- `tool-call`: `what` is not repeated; the header carries `name`, `toolUseId`, `madeBy` and `resultKind`, then a `TOOL INPUT` frame holds the parsed JSON input as text,
  and a `TOOL RESULT` frame holds the joined result in full when one is present.

Tool result frames cover every parser result kind:
`inline` holds its text and, when an attachment delivered poll events beside it,
a `TOOL RESULT EVENTS` block with one framed `TOOL EVENT` per envelope;
`file` names its path and holds the whole file text;
`missing-file` names its path with `readable=false` and holds the record text;
`encrypted` names its content type when present with `readable=false` and holds the parser's statement that it cannot be read.
A tool call with no joined result carries `resultKind=null` and no result frame.
A message kind, tool result kind or skip reason outside the parser's types throws `AdvisorSerializedConversationError` naming the value, never dropping it silently.

### Closing, question and what was left out

The opening frames the text with `CONVERSATION BEGIN` and explains the nonce rule.
The closing frames `CLOSING BEGIN` to `CONVERSATION END` and holds:

- the focus question inside `FOCUS QUESTION` frames when it is present and not blank,
  or `No focus question was supplied.` otherwise;
- a line for an empty conversation when the parser returned no messages;
- one line for every parser skip, with its counts and reason:
  unknown record kinds by raw type and count,
  unreadable lines by count,
  missing, unreadable and refused tool result files by path, tool identifier and error,
  missing preserved records by identifier,
  script-made tool calls with both the record count and the result count and the note that the worker saw only the script's result,
  missing parent records and parent loops by identifier,
  tool results with no kept call,
  and unsupported content blocks by type and count.
  Values from records are JSON encoded in those lines.

### Joining a whole-message fit

`joinSerializedConversation` takes the serialized parts and a `WholeMessageFit` from
`@monochromatic-dev/advisor-evidence-size/ts`.
It joins the opening,
the fit's kept items in order with its omission marker,
and the closing into one text.
Each kept item is its own framed text unchanged.
The omission marker text from the cutter is wrapped in nonce-bearing `OMITTED MIDDLE` frame lines carrying its counts,
so marker-like conversation content cannot pass for the fit's marker.
The package does not call the cutter in product code;
only the join tests call `fitWholeMessages` to show the two fit together.

### Serialization exports

- `serializeConversation` and `joinSerializedConversation` from `src/serialized-conversation.ts` and `src/serialized-conversation-join.ts`;
- `AdvisorSerializedConversationError` and its `AdvisorSerializedConversationErrorKind` from `src/serialized-conversation-error.ts`;
- `SerializedConversation`, `SerializedConversationItem`, `SerializeConversationOptions` and `JoinSerializedConversationOptions` from `src/serialized-conversation-types.ts`.

### Serialization tests

`src/serialized-conversation.unit.test.ts` covers every message kind and tool result kind in the parser's unions,
with compile-time union comparisons so a new kind fails a test,
every skip reason with its counts,
an empty conversation,
the question present, absent and blank,
a generated nonce per text and an injected one,
refusals for unknown message, result and skip kinds,
hostile content holding labels, frame lines with another nonce, the cutter's marker text, quotes, newlines and control characters,
and a `fitWholeMessages` call whose joined text holds the opening, the framed marker and the closing.
