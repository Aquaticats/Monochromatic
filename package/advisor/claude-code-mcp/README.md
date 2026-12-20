# @monochromatic-dev/advisor-claude-code-mcp

The reviewer process boundary and the calling-conversation finder of the Claude Code advisor MCP server.

The package starts `claude -p` for one model,
writes a text on its standard input,
reads the JSON result the run prints,
and asks each model of an ordered list in turn until one answers.
It also finds which Claude Code session file holds the conversation that made one MCP tool call
and the record that conversation ends at.
The MCP tool,
the settings file,
the call ledger and the serialized conversation text are later pieces and are not in this package.

## Status

Unapproved and non-final.

The run that wrote this package wrote its code,
build,
unit tests,
types and lint,
and checked them with the stand-in described under "Tests".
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
- The MCP tool,
  settings file,
  ledger and serialized conversation text belong to later runs.
- The finder does not cover a resume inside one process, a subagent calling from a script, several scripts at once,
  or nested and duplicate-call-id subagent files, as the section above states.
