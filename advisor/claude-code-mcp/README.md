# @monochromatic-dev/advisor-claude-code-mcp

The Claude Code advisor stdio MCP server with one `advisor` tool,
built from the reviewer process boundary,
the calling-conversation finder,
the settings reader,
the call ledger,
the serialized conversation writer and the whole-message cutter.

The server starts `claude -p` for one model,
writes a text on its standard input,
reads the JSON result the run prints,
and asks each model of an ordered list in turn until one answers.
It finds which Claude Code session file holds the conversation that made one MCP tool call
and the record that conversation ends at,
reads the owner's global settings file,
appends one line per call to the call ledger,
and returns the reviewer's answer with a final line naming the conversation it read,
the model,
any fallback reason and whether the review saw a cut conversation.
It registers nothing and changes no owner setting.

## Status

Unapproved and non-final.

The runs that wrote this package wrote its code,
build,
unit tests,
types and lint,
and checked the reviewer boundary,
the settings and ledger,
the calling-conversation finder,
the serialized text and the MCP server with stand-ins and hand-written session fixtures in disposable homes.
No independent review has read the package,
and no test starts the real `claude` or a real Claude Code session;
the coordinating session checked the built server from real Claude Code sessions
(`doc/handover/claude-code-mcp-advisor-grilling-evidence/the-built-server-called-from-real-sessions.txt`).
The server's behavior claims below rest on its built-artifact tests over the test's stand-in and record fixtures
built from the probe records,
not on a real Claude Code invocation.

## Starting the server

The package declares the bin `advisor-mcp` pointing at `src/index.ts`,
and the build emits the bundled program at `dist/final/node/index.published.mjs`.
Build it with:

```sh
# repository root
pants --no-pantsd export-codegen //package/advisor/claude-code-mcp:build
```

In this checkout the built entry `dist/final/node/index.mjs` is a launcher that runs the source beside it,
so start it with `node` or through the bin:

```sh
# repository root; speaks MCP 2026-07-28 over stdin and stdout
node package/advisor/claude-code-mcp/dist/final/node/index.mjs
```

The server expects Claude Code to set `CLAUDE_CODE_SESSION_ID` and `CLAUDE_PROJECT_DIR` in its environment,
and each `tools/call` request to carry `_meta["claudecode/toolUseId"]`.
It serves only MCP revision 2026-07-28 through `@monochromatic-dev/mcp-stdio`;
see that package's README for the removed `initialize` handshake and the health-check caveat.

### User-scope registration

The package registers nothing itself.
On this repository's machine the built entry is registered at user scope,
as `package/mcp/mvm` and `package/search-fetch/mcp` are:

```sh
# run once, from any folder
claude mcp add --scope user advisor -- node /absolute/path/to/Monochromatic/package/advisor/claude-code-mcp/dist/final/node/index.mjs
```

The user-scope entry that command writes:

```json
{
  "mcpServers": {
    "advisor": {
      "type": "stdio",
      "command": "node",
      "args": ["/absolute/path/to/Monochromatic/package/advisor/claude-code-mcp/dist/final/node/index.mjs"]
    }
  }
}
```

The user settings that go with it:

- `CLAUDE_CODE_DISABLE_ADVISOR_TOOL` set to `1` in `env`,
  which turns Claude Code's built-in advisor off;
- `mcp__advisor__*` in `permissions.allow`,
  which lets a headless session call the tool;
- `CLAUDE_CODE_MCP_AUTO_BACKGROUND_MS` set to `60000` in `env`,
  which moves a call in the main conversation that runs past a minute to a background task.

Each new session starts the server from the built file,
so a build of this package changes the advisor of every session started after it.

## The advisor tool

The server is named `advisor` and exposes one tool named `advisor` (`mcp__advisor__advisor`).
Its tool list entry carries:
its name,
the description naming the three decision points from Q11
(before committing to an approach,
when an error keeps recurring,
and before declaring the task done),
one optional `question` string argument,
and `_meta: { "anthropic/alwaysLoad": true }`.
The server's MCP `instructions` carry the same three decision points.

The tool asks `@monochromatic-dev/mcp-stdio` for the request `_meta` and a cancellation signal,
and sets `runsConcurrently` so each call runs side by side with its own reviewer run (Q29).
A call cancelled while its reviewer runs ends the reviewer's process group;
its reply is withheld by the transport,
and its ledger line still records `cancelled`.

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
"Starting the reviewer" and "Model choice,
fallback and the answer text",
and from the request captures in
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md`:
the probe record measured that `--setting-sources ''` removes the owner's auto-mode rules and additional folder,
and that the built-in advisor is removed by the environment variable below.
`--fallback-model`,
`--max-budget-usd`,
`--bare` and resume flags are never passed;
the server drives the ordered fallback itself so it can name why an earlier model did not answer,
and a call has no money cap,
as the owner decided (Q43 in `doc/handover/claude-code-mcp-advisor-grilling.md`).
The deadline is an input of the code that composes a call;
the entry file passes `ADVISOR_CALL_DEADLINE_MS`,
twice the longest advisor call measured on a recorded long session
(332.4 s;
`doc/handover/claude-code-mcp-advisor-grilling-evidence/measurements-of-the-reviewer-on-recorded-long-sessions.md`).
The reviewer effort is an optional input of `createAdvisorServer` and `runAdvisorCall`,
passed to every attempt;
the entry file passes the named constant `ADVISOR_REVIEWER_EFFORT` (`xhigh`) beside the deadline constant;
one comparison of `high` and `xhigh` is recorded beside it,
and the spread between repeated runs that would let it decide is not measured.
When no effort is given,
no `--effort` argument is passed.

The reviewer's environment is built from the base environment,
with every inherited variable whose name starts with `CLAUDE` removed
(probe four measured a run with every Claude variable removed answering normally),
then with:

- `CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1`,
  which the probe record measured removing the built-in `advisor` tool and guidance from a reviewer request;
- `MONOCHROMATIC_DEV_ADVISOR_REVIEWER_RUN=1`,
  the exported recursion-guard marker whose exact name is this package's choice.

The text is written to standard input with backpressure and no shell,
so quotes,
newlines and option-like words stay text,
and an input larger than a pipe buffer arrives whole.

## Outcomes and fallback

Each attempt is classified from the fields a real `claude -p --output-format json` result printed,
as recorded in `doc/handover/claude-code-mcp-advisor-grilling-evidence/`:

- an answer:
  `is_error: false`,
  a non-blank string `result` and a `modelUsage` object naming one model (real runs,
  `long-conversation-review-by-fable-result.txt` and probe record question six);
- input too large,
  recognized by fields rather than one exact sentence:
  either the pre-send shape with `terminal_reason: blocking_limit` and `api_error: prompt_too_long`,
  or the API shape with `terminal_reason: prompt_too_long`,
  `api_error_status: 400` and `api_error_type: invalid_request_error` (both shapes in the record [`doc/handover/claude-code-mcp-advisor-grilling-evidence/two-shapes-of-a-size-refusal-from-claude-print.txt`](../../../doc/handover/claude-code-mcp-advisor-grilling-evidence/two-shapes-of-a-size-refusal-from-claude-print.txt));
  either returns at once as `status: 'input-too-large'` because cutting the text is the caller's job,
  not a reason to ask the next model;
- an answer cut at the output limit:
  `api_error: max_output_tokens` or `stop_reason: max_tokens` (real run,
  probe record question five);
- an empty answer:
  a blank `result` string (a stand-in boundary fixture);
- output that is not the expected JSON:
  malformed stdout or a JSON result missing its required fields (stand-in fixtures);
- a plan-limit refusal:
  `is_error: true`,
  `terminal_reason: api_error`,
  `api_error: usage_limit_reached`,
  `api_error_status: 429` and `api_error_type: rate_limit_error`
  (real capture in "The plan-limit refusal" of
  [`doc/handover/claude-code-mcp-advisor-grilling-evidence/measurements-of-the-reviewer-on-recorded-long-sessions.md`](../../../doc/handover/claude-code-mcp-advisor-grilling-evidence/measurements-of-the-reviewer-on-recorded-long-sessions.md));
  it becomes `plan-limit-reached` with a reason saying the plan's usage limit
  for that model is reached and naming no reset time,
  because the reset times the harness gives are unreliable,
  and the server still asks the next model;
- an error result:
  `is_error: true` after the cases above,
  including a `usage_limit_reached` refusal missing any of the recorded fields
  (other rate-limit fields copied from the probe's local-endpoint stand-in in question six);
- a failed start:
  the process never spawned (Node spawn error);
- a run that outlived the shared deadline,
  or a cancelled call:
  the runner sends `SIGKILL` to the detached reviewer process group and waits for the process to close.
  A reviewer that had already exited by itself when the deadline was reached has answered:
  its output is read like any other.

An answer returns `status: 'answered'` with the answer,
the reported model name from `modelUsage`,
the model's reported `contextWindow` in tokens when the JSON named one (`OLR`:
read from the owner,
never typed),
the requested model,
why each earlier model did not answer,
and every attempt with its token counts and timing.
Every other model failure asks the next model in the list.
When no model answers,
or on cancellation or the shared deadline,
`runReviewer` throws `AdvisorReviewerError` carrying `kind` and every `attempts` entry.

## One tool call

The tool handler composes the package pieces in this order:

- resolve the calling session id from `CLAUDE_CODE_SESSION_ID` and the tool-call id from request `_meta`;
- refuse when the recursion marker variable is present in the server environment;
- read the settings file and refuse when it is invalid or `enabled` is false;
- refuse when the session id or tool-call id is missing;
- find the calling conversation with `findCallingConversation`,
  refusing with the finder's plain reason and a fix when it cannot be traced to a file;
- read the conversation with `readConversationContext` and write it with `serializeConversation`;
- send the full text to `runReviewer`,
  and after each `input-too-large` refusal send again with a whole-message fit from `fitWholeMessages`;
- format the answer with `formatAdvisorAnswer`,
  whose last line names the conversation it read,
  the answering model,
  earlier fallback reasons,
  any unknown record kinds the parser skipped,
  and any cut conversation;
- append one ledger line for the call however it ended.

### Size refusals and whole-message cuts

The first attempt sends the full serialized text.
A refusal that names both its request size and its limit gives the next room through `sizeRefusalNumbers`:
the next fit scales the refused fit's characters by that limit over that request size,
less a named margin because the recorded API shape prints both numbers as estimates
(`~751246 tokens (limit 200000)` in shape two of
[`doc/handover/claude-code-mcp-advisor-grilling-evidence/two-shapes-of-a-size-refusal-from-claude-print.txt`](../../../doc/handover/claude-code-mcp-advisor-grilling-evidence/two-shapes-of-a-size-refusal-from-claude-print.txt)).
A refusal that names no sizes,
such as the measured nine-megabyte refusal of shape one,
is answered by halving the previous fit's characters.
The server then calls `fitWholeMessages` with the room,
bounded by the reported context window in tokens as a conservative one-character-per-token cap when the refusal JSON reports one.
This is written beside the rule in `src/advisor-review-with-fitting.ts`.
Attempts remain bounded by the logarithm of the conversation's size,
not its message count.
The final fit's `cut`,
`omittedItems` and `omittedChars` become the answer's cut notice.
When no whole-message fit can be shorter,
the tool refuses with the reason and a fix.

### Refusals the calling model sees

Every refusal and failure is a tool result with `isError: true` and plain text saying what happened and what would fix it:
disabled settings,
invalid settings naming the file and key,
the recursion marker,
missing session or tool-call metadata,
a conversation that cannot be traced to a file,
a conversation that cannot be cut small enough,
an exhausted model list,
a deadline,
or an unexpected failure.
A cancelled call's reply is withheld by the transport.

## Settings

The settings live in one global file at `~/.config/monochromatic-dev/advisor/claude-code.jsonc`,
or under an absolute `XDG_CONFIG_HOME` in `monochromatic-dev/advisor/claude-code.jsonc`.
On Windows they live in `%APPDATA%\monochromatic-dev\advisor\claude-code.jsonc`,
or under an absolute `XDG_CONFIG_HOME` on Windows too.
When that file is absent on Windows,
the earlier version's settings file under `%USERPROFILE%\.config\monochromatic-dev\advisor\claude-code.jsonc`
is read instead and that fallback is logged once.
There is no project file.

`readAdvisorSettings` returns the defaults when the file is absent:
`enabled` is `true` and `reviewerModels` is `["fable", "opus"]`.
A present file is JSON with comments and trailing commas and holds only these keys:

- `enabled`:
  `true` or `false`;
- `reviewerModels`:
  an ordered list of one or more non-empty model names,
  each tried in turn until one answers.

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

Every call appends one line to `~/.local/state/monochromatic-dev/advisor/calls.jsonl`,
or under an absolute `XDG_STATE_HOME` in `monochromatic-dev/advisor/calls.jsonl`.
On Windows it appends to `%LOCALAPPDATA%\monochromatic-dev\advisor\calls.jsonl`,
or under an absolute `XDG_STATE_HOME` on Windows too;
the earlier version's ledger under `%USERPROFILE%\.local\state` is not read.
The writer creates the folder when it is absent.
Each line is a JSON object with:

- `time`:
  ISO 8601 finish time,
  defaulting to the moment of writing;
- `sessionId` and `toolCallId`:
  the calling session and tool call identifiers,
  with `(unknown)` when a refusal arrived without one;
- `model`:
  the reported model that answered,
  when one did;
- `fallbackReason`:
  why an earlier model did not answer,
  when one failed;
- `serializedTextBytes`:
  size of the full serialized conversation text in UTF-8 bytes before any size cut,
  zero when the call refused before serialization;
- `tokens`:
  total tokens the call used,
  each attempt counted once,
  including size-refusal retries and fallback attempts;
  input,
  cache-creation,
  cache-read and output counts are summed and thinking is not counted twice inside output;
- `seconds`:
  wall-clock seconds the call took;
- `outcome`:
  how the call ended,
  one of `answered`,
  `disabled`,
  `settings-invalid`,
  `recursion-refused`,
  `missing-call-metadata`,
  `conversation-not-found`,
  `input-too-large`,
  `reviewer-exhausted`,
  `reviewer-deadline`,
  `cancelled` or `error`.

One line is written for every call,
however it ended.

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

- `sessionId`:
  the value of `CLAUDE_CODE_SESSION_ID`;
- `projectFolder`:
  the caller's project folder from `CLAUDE_PROJECT_DIR`,
  or the server's working folder;
- `toolUseId`:
  the value of `_meta['claudecode/toolUseId']` from the `tools/call` request;
- optional `homeFolder` (defaulting to the runtime's home folder),
  `logger`,
  `serverStartedAtMs` (defaulting to the finder's call time;
  `createAdvisorServer` captures its own start time and passes it through),
  `waitLimitMs` and `pollIntervalMs`.

The project folder is resolved to an absolute path
and its session folder sits under `<homeFolder>/.claude/projects`,
named with every character outside ASCII letters and digits replaced by a hyphen,
as `doc/handover/claude-code-mcp-advisor-grilling-evidence/probe-seven-server-source.txt` measured.
Candidate root session files in that folder are the file named `<sessionId>.jsonl`
and every other `.jsonl` file whose records carry `sessionId`
as their top-level `session_id` field.
Choosing among files reads only each file's metadata,
one look per file.
A file whose modification time is older than `CALLING_CONVERSATION_RECENT_FILE_WINDOW_MS` (120000 ms,
two minutes) is never opened.
That window is sized from a session folder of 170 files and about 18 GB,
measured on 2026-12-20
([the measurement record](../../../doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md#the-sizes-of-real-session-files-and-what-reading-them-whole-costs-2026-12-20t130430-0500));
the live call's record appeared between 11 ms and about one second into the call
([the probe records](../../../doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md#probes-of-what-a-calling-session-gives-a-stdio-mcp-server)).
The environment-named file is a candidate by its name.
For each other recent file the finder reads the end of the file
to see whether a record carries `sessionId` as `session_id`,
going further back only while no record states a `session_id`.
The file written last by modification time is tried first;
equal times fall back to path order.
The finder does not rely on `derived-from` records:
probe eight measured that after a second `/clear` the new file's `derived-from` names only the file before it,
while its `assistant`,
`user` and `attachment` records still carry the calling process's id as `session_id`.

File content is read from its end through `readSessionTranscript` with `tailBytes`.
The first window is `CALLING_CONVERSATION_TAIL_WINDOW_BYTES` (262144 bytes,
256 KiB),
the same last-262144-byte window the cost-dismissal reader uses;
the measured example assistant records in
`doc/handover/claude-code-mcp-advisor-grilling-evidence/shapes-of-the-records-in-an-interactive-code-mode-session.txt`
carry strings at most 3,784 characters long.
When the answer is absent the window doubles until it covers the whole file or reaches
`CALLING_CONVERSATION_TAIL_SEARCH_LIMIT_BYTES` (4194304 bytes,
4 MiB).
That bound is sized from the measured workload:
the largest measured file was 6.7 GB,
a whole-file read exhausted a four-gigabyte heap
([the measurement record](../../../doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md#the-sizes-of-real-session-files-and-what-reading-them-whole-costs-2026-12-20t130430-0500)),
and the longest string in the measured example records is 51,099 characters.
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
A partial trailing line is ignored by the session-transcript reader,
so it cannot match by substring.

The session file is still being written while the tool runs,
so the finder polls until the record exists,
bounded by `CALLING_CONVERSATION_WAIT_LIMIT_MS` (5000 ms) with `CALLING_CONVERSATION_POLL_INTERVAL_MS` (25 ms).
The shipped wait bound is sized from the recorded measurements:
probe two saw the assistant record absent at 1 ms and present at 51 ms,
probe four saw it absent at 201 ms and present at 1005 ms,
probe one saw a subagent call's record absent at 54 ms and present at 202 ms,
and probe six saw a script's assistant record present at 11 ms.
Unchanged files are not reread;
the reader caches a file's tail window by size and modification time.

For a call made from a script in Code Mode,
the request's `toolUseId` starts `repl_`.
Real transcripts on 2026-12-25 and 2026-12-26 showed the record such a call
leaves with the exact `repl_` id is written later than the call:
in measured subagent transcripts from 11 ms to 928 ms after the advisor call finished,
and in measured main transcripts about 60 s after the call started,
when the call moved to a background task.
That record therefore cannot find a live call.
What is on disk before the call starts is the assistant message holding the
REPL `tool_use` whose script text names the advisor tool:
in the measured real transcripts it stood 127 to 836 ms before the call
started in subagents and 528 to 631 ms before it in main.
A running script also has an early async placeholder result
(`toolUseResult.asyncDispatched: true`) written about 90 ms after that message;
another script in the same window is running while no later record delivers its end event.
The end event is an event element of kind `repl-eval` whose own opening tag names its `eval` number,
like `<event nonce="..." kind="repl-eval" at="..." eval="776" ms="5042" status="settled">`,
with its attributes in any order.
Real records carried it in the content of a Poll result,
in `poll_events` attachments and in queued delivery records;
an immediate result without an event also finishes the script.
A bare matching number in other text,
a status line such as `1 eval pending: #776 running`,
and an event quoted inside another event body are not deliveries.
The finder therefore looks for running REPL script candidates whose script text contains the advisor tool name,
in every candidate main file (where a matching `call-started` record is also required,
as today) and every direct `subagents` file.
Exactly one candidate is read up to and with that REPL message.
More than one candidate is narrowed by the focus question when the tool got one
that literally stands in the script text;
if that leaves more than one,
candidates whose REPL message started before the server's own start
(`serverStartedAtMs`) are left out when at least one newer candidate remains,
so a script that never got an end before a restart does not make every later call ambiguous.
If exactly one candidate remains,
that conversation is read;
otherwise the finder refuses with `script-call-ambiguous`,
naming every remaining candidate and the server start rule,
and telling the caller to pass a focus question that appears in only one
running script or call the advisor tool directly.
No candidate within the bounded wait refuses with `script-call-record-not-found`,
saying the REPL message naming the advisor tool
was not on disk yet and telling the caller to call the advisor tool directly.
It never chooses the newest file by guess.

The result carries `transcriptPath`,
`endRecord`,
`endRecordUuid` when the record has one,
`foundBy` (`call-record`,
`newest-started-call` or `running-script`),
`foundIn` (`environment-named-file` or `environment-naming-file`,
naming the selected root file;
a subagent transcript sits under that root session's `subagents` folder),
`conversationKind` (`main-conversation` or `subagent-conversation`)
and `conversationDescription` for a subagent when its sibling `.meta.json` file records a non-blank `description`.
The answer's last line names the conversation it read:
the main conversation,
or the subagent by its description.

Refusals are `CallingConversationFinderError` instances with plain messages naming what was looked for and where
and one of these kinds:
`invalid-input`,
`session-folder-not-found` (a session started with `--no-session-persistence` leaves no folder),
`session-folder-unreadable`,
`session-file-not-found`,
`session-file-search-bound-reached`,
`call-record-not-found`,
`script-call-ambiguous`,
`script-call-record-not-found`,
`started-call-not-found` and `started-call-record-not-found`.
The finder also exports `CALLING_CONVERSATION_RECENT_FILE_WINDOW_MS`,
`CALLING_CONVERSATION_TAIL_WINDOW_BYTES` and `CALLING_CONVERSATION_TAIL_SEARCH_LIMIT_BYTES`
as the stated bounds.

What the finder does not cover:

- a resume inside one process,
  which the probe record did not measure;
- a script call whose running REPL message naming the advisor tool is not on disk within the bounded wait,
  which is refused with `script-call-record-not-found` instead of guessed;
- several running scripts that could be the caller when no focus question
  stands in only one script and no newer script stands after the server's start,
  which is refused with `script-call-ambiguous` instead of choosing one;
- nested subagents,
  where only direct `subagents` files are searched.

Second and later `/clear` commands in one process are covered through `session_id`,
because probe eight measured all cleared files carrying the calling process's id that way.

## Exports

- `readAdvisorSettings`,
  `parseAdvisorSettings`,
  `AdvisorSettingsError` and `DEFAULT_ADVISOR_SETTINGS` from `src/advisor-settings.ts`;
- `appendAdvisorLedgerEntry`,
  `readAdvisorLedger` and `AdvisorLedgerError` from `src/advisor-call-ledger.ts`;
- `advisorSettingsFilePath`,
  `advisorLedgerFilePath` and the `AdvisorUserPathOptions` type from `src/advisor-user-paths.ts`;
- `createAdvisorServer` and `CreateAdvisorServerOptions` from `src/advisor-server.ts`,
  which takes the call deadline in milliseconds and optional effort,
  environment,
  home,
  working folder and executable overrides;
- the server name,
  title,
  tool name,
  instructions,
  description,
  question description and `_meta` constants from `src/advisor-server-text.ts`;
- the `AdvisorCallOutcome` type from `src/advisor-call-types.ts`;
- the `AdvisorSettings`,
  `AdvisorLedgerEntry`,
  `AdvisorLedgerEntryInput`,
  `AdvisorLedgerRead` and `AppendAdvisorLedgerEntryOptions` types;
- `runReviewer` from `src/reviewer-run.ts`;
- `AdvisorReviewerError` from `src/reviewer-error.ts`;
- `reviewerArguments` and `reviewerEnvironment` from `src/reviewer-environment.ts`;
- `ADVISOR_REVIEWER_MARKER_VARIABLE`,
  `ADVISOR_REVIEWER_MARKER_VALUE`,
  `REVIEWER_DISABLE_ADVISOR_VARIABLE` and `REVIEWER_DISABLE_ADVISOR_VALUE` from `src/reviewer-environment.ts`;
- the result,
  attempt,
  usage,
  fallback,
  option and error-kind types from `src/reviewer-types.ts`;
- `findCallingConversation` from `src/find-calling-conversation.ts`;
- `CallingConversationFinderError` from `src/calling-conversation-error.ts`;
- `CALLING_CONVERSATION_WAIT_LIMIT_MS` and `CALLING_CONVERSATION_POLL_INTERVAL_MS` from `src/finding-call-record.ts`;
- the finder option,
  result,
  found-by,
  found-in and error-kind types from `src/calling-conversation-types.ts`.

## Tests

`src/advisor-server.unit.test.ts` starts the built server `dist/final/node/index.mjs`,
speaks newline-delimited MCP JSON-RPC to it over its standard streams,
uses a stand-in `claude` written by the test,
and builds session folders by hand in disposable homes.
It covers the tool list entry and decision-point instructions,
a direct call from start to answer,
a script call from a running script in the main transcript whose answer names the main conversation,
a script call from a subagent transcript whose answer names its description,
a script call refused when no running script names the advisor tool,
a subagent call,
the focus question passed on,
the advisor turned off,
malformed settings,
a call from inside a reviewer run,
a conversation that cannot be found,
a missing tool-call id,
a size refusal followed by whole-message cuts and an answer with the cut notice and bounded attempts,
including the API `prompt_too_long` shape that states its request size and limit,
a first model failing and the second answering with reasons in the last line,
a first model refusing for its plan usage limit with no reset time in the last line or ledger,
every model failing,
a deadline,
passing the configured effort to the first attempt,
the attempt after a size refusal and the second model,
passing no `--effort` when no effort is given,
a cancel ending the reviewer process,
two calls side by side each with its own answer and ledger line,
and the ledger line of each case.
Its stand-in and fixtures are stand-ins for real Claude Code,
not captures of a real session.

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
an effort passed as `--effort` and no `--effort` when none is given,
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
the Windows folders and the earlier Windows settings location,
ledger folder creation,
torn last line skipping and recovery,
malformed complete lines,
and two writer processes appending at once.

`src/find-calling-conversation.unit.test.ts` builds session folders by hand in a disposable home folder
from the record shapes in the probe records.
It covers a direct call found at once,
a direct call whose record appears after a wait,
a script call in the main conversation whose running script names the advisor tool,
a script call in one subagent transcript named by its description,
two subagent transcripts where one holds the call,
two running subagent scripts disambiguated by focus question,
two running script candidates refused as ambiguous,
a later bare eval number keeping a script running,
a later pending status line keeping a script running,
a quoted `repl-eval` event inside a delivered event keeping its script running,
a stale script before the server start left out beside a newer running one,
two scripts running after the server start still refused as ambiguous,
a finished script whose `repl-eval` event was delivered is ignored,
a running script message written late is found after a bounded wait,
a script message cut off mid-line,
a running script candidate near the end of a very long transcript,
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
pants --no-pantsd export-codegen //package/advisor/claude-code-mcp:build
pants --no-pantsd export-codegen //package/advisor/claude-code-mcp:test.unit
pants --no-pantsd export-codegen //package/advisor/claude-code-mcp:lint
```

## Open

- The spread between repeated reviews is not measured,
  so the comparison of reviewer efforts decides nothing yet.
- The finder does not cover a resume inside one process,
  nested subagent files,
  or script calls whose running REPL message naming the advisor tool is not on disk within the bounded wait,
  as the section above states.
- Whether a size refusal reports a context window is unmeasured;
  the retry uses a reported window when present,
  the refusal's stated request size and limit when it names both,
  and halving when it names neither.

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
so code,
logs and control characters reach the reviewer as written.
Conversation content that holds the writer's labels,
frame-shaped lines with another nonce,
or the cutter's marker text stays inside its own item frame and cannot pass for a frame of this text.

### Items and what each says

There is one framed item per parser message,
in conversation order.
The item header states `what`,
`kind`,
and the provenance fields the parser gave:

- `user-message`:
  `what` is `owner's words` for a non-meta `human` origin,
  `harness text` for meta text,
  and `user-role text` for another origin;
  `from` and `isMeta` follow the parser's record-derived values.
- `attachment`:
  `what` is `harness text`,
  with `attachmentType`,
  `from`,
  `renderedRole` and `isMeta`;
  an absent optional field is written as `null`.
- `project-instructions`:
  `what` is `project instructions`,
  with `from`,
  `renderedRole` and `isMeta`.
- `compaction-summary`:
  `what` is `compaction summary`,
  with `from`.
- `model-thinking`:
  `what` is `model thinking`.
- `model-text`:
  `what` is `model text`.
- `tool-call`:
  `what` is not repeated;
  the header carries `name`,
  `toolUseId`,
  `madeBy` and `resultKind`,
  then a `TOOL INPUT` frame holds the parsed JSON input as text,
  and a `TOOL RESULT` frame holds the joined result in full when one is present.

Tool result frames cover every parser result kind:
`inline` holds its text and,
when an attachment delivered poll events beside it,
a `TOOL RESULT EVENTS` block with one framed `TOOL EVENT` per envelope;
`file` names its path and holds the whole file text;
`missing-file` names its path with `readable=false` and holds the record text;
`encrypted` names its content type when present with `readable=false` and holds the parser's statement that it cannot be read.
A tool call with no joined result carries `resultKind=null` and no result frame.
A message kind,
tool result kind or skip reason outside the parser's types throws `AdvisorSerializedConversationError` naming the value,
never dropping it silently.

### Closing, question and what was left out

The opening frames the text with `CONVERSATION BEGIN` and explains the nonce rule.
The closing frames `CLOSING BEGIN` to `CONVERSATION END` and holds:

- the focus question inside `FOCUS QUESTION` frames when it is present and not blank,
  or `No focus question was supplied.` otherwise;
- a line for an empty conversation when the parser returned no messages;
- one line for every parser skip,
  with its counts and reason:
  unknown record kinds by raw type and count,
  unreadable lines by count,
  missing,
  unreadable and refused tool result files by path,
  tool identifier and error,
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
- `SerializedConversation`,
  `SerializedConversationItem`,
  `SerializeConversationOptions` and `JoinSerializedConversationOptions` from `src/serialized-conversation-types.ts`.

### Serialization tests

`src/serialized-conversation.unit.test.ts` covers every message kind and tool result kind in the parser's unions,
with compile-time union comparisons so a new kind fails a test,
every skip reason with its counts,
an empty conversation,
the question present,
absent and blank,
a generated nonce per text and an injected one,
refusals for unknown message,
result and skip kinds,
hostile content holding labels,
frame lines with another nonce,
the cutter's marker text,
quotes,
newlines and control characters,
and a `fitWholeMessages` call whose joined text holds the opening,
the framed marker and the closing.
