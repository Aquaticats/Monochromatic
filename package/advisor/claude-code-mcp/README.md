# @monochromatic-dev/advisor-claude-code-mcp

The reviewer process boundary of the Claude Code advisor MCP server.

The package starts `claude -p` for one model,
writes a text on its standard input,
reads the JSON result the run prints,
and asks each model of an ordered list in turn until one answers.
The MCP tool,
the settings file,
the call ledger and the session-file reading are later pieces and are not in this package.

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

## Exports

- `runReviewer` from `src/reviewer-run.ts`;
- `AdvisorReviewerError` from `src/reviewer-error.ts`;
- `reviewerArguments` and `reviewerEnvironment` from `src/reviewer-environment.ts`;
- `ADVISOR_REVIEWER_MARKER_VARIABLE`, `ADVISOR_REVIEWER_MARKER_VALUE`, `REVIEWER_DISABLE_ADVISOR_VARIABLE` and `REVIEWER_DISABLE_ADVISOR_VALUE` from `src/reviewer-environment.ts`;
- the result, attempt, usage, fallback, option and error-kind types from `src/reviewer-types.ts`.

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
  ledger and session-file reading belong to later runs.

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
