# @monochromatic-dev/advisor-claude-code-mcp

The reviewer process boundary, settings reader and call ledger of the Claude Code advisor MCP server.

The package starts `claude -p` for one model,
writes a text on its standard input,
reads the JSON result the run prints,
and asks each model of an ordered list in turn until one answers.
It also reads the owner's global settings file and appends one line per call to the call ledger.
The MCP tool and the session-file reading are later pieces and are not in this package.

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

## Validation

```sh
pants --no-pantsd export-codegen //package/advisor/claude-code-mcp:test.unit
pants --no-pantsd export-codegen //package/advisor/claude-code-mcp:lint
```

## Open

- The real `claude` check against the built package is the coordinating session's later step.
- Reviewer effort and the shipped deadline are still unmeasured.
- The MCP tool and the session-file reading belong to later runs.
