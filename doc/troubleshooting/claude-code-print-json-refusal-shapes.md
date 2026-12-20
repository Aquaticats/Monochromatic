# Claude Code 2.1.353 --print --output-format json reports refusals in several JSON shapes

Unapproved and non-final.
Written 2026-12-20T16:48:32-05:00 by the documentation run
`troubleshooting-claude-print-refusals-and-session-id-after-clear`.
No one has checked this document yet,
and it cites no owner acceptance.
Open:
the recorded invocations were not re-run for this document,
and Claude Code's own source was not read.

## Symptom

`claude --print --output-format json` on Claude Code 2.1.353 (`claude --version`) reports a refused input,
a plan usage limit,
and an answer cut at the output limit with different JSON fields.
Each captured size refusal reported `is_error: true` and exited with status 1,
but the fields differ between the shape refused before sending and the shape refused by the API after sending.

### Size refusal, shape one: refused before sending

[The two-shapes record][two-shapes record] says shape one was seen with 1.6 MB and 9 MB of made-up filler lines,
and with the serialized text of a real conversation under a one-sentence system prompt.
The fields are as the program printed them:

```json
// doc/handover/claude-code-mcp-advisor-grilling-evidence/two-shapes-of-a-size-refusal-from-claude-print.txt, shape one
{
 "is_error": true,
 "subtype": "success",
 "terminal_reason": "blocking_limit",
 "api_error": "prompt_too_long",
 "api_error_status": null,
 "result": "Prompt is too long",
 "total_cost_usd": 0
}
```

The result text is only `Prompt is too long`;
it names no request size and no limit.

### Size refusal, shape two: refused by the API after sending

[The two-shapes record][two-shapes record] says shape two was seen with the reviewer's own arguments
and the serialized text of a real conversation of 2,219,715 characters,
alike in the repository folder and in an empty folder.
The result names the request size and the limit,
both as estimates:

```json
// doc/handover/claude-code-mcp-advisor-grilling-evidence/two-shapes-of-a-size-refusal-from-claude-print.txt, shape two
{
 "is_error": true,
 "subtype": "success",
 "terminal_reason": "prompt_too_long",
 "api_error_status": 400,
 "api_error_type": "invalid_request_error",
 "stop_reason": "stop_sequence",
 "result": "Prompt is too long · the request is ~751246 tokens (limit 200000) but this conversation is only ~555416 tokens — the rest is system prompt, tool definitions, and attachment content. A single-exchange conversation cannot be compacted; reduce attached files/tools or start with less context.",
 "cost": 0
}
```

The reviewer's arguments in that capture are listed in the record as `--print`,
`--model claude-haiku-4-5`,
`--setting-sources ''`,
`--system-prompt` with a prompt of 531 characters,
`--tools ''`,
`--safe-mode`,
`--strict-mcp-config`,
`--no-session-persistence`,
and `--output-format json`.

### Plan usage limit refusal

A one-line `claude --print --model fable` run with the reviewer's flags printed these fields and exited with status 1,
right after two measurement runs were refused because the plan's Fable limit was reached
([the measurements record][measurements record],
"The plan-limit refusal"):

```json
// doc/handover/claude-code-mcp-advisor-grilling-evidence/measurements-of-the-reviewer-on-recorded-long-sessions.md, "The plan-limit refusal"
{
  "is_error": true,
  "subtype": "success",
  "terminal_reason": "api_error",
  "api_error": "usage_limit_reached",
  "api_error_status": 429,
  "api_error_type": "rate_limit_error",
  "total_cost_usd": 0,
  "result": "You've hit your Fable limit · resets <time withheld>. Switch to another model, or manage usage credits at https://claude.ai/settings/usage?from=cc_cli_limit_message, to continue."
}
```

The result text names a reset time.
The measurements record withholds it,
because reset times the harness gives are not reliable,
and the repository's handling drops it too.

### Answer cut at the output limit

[The probes record][probes record],
Question five,
ran a long-answer input with `CLAUDE_CODE_MAX_OUTPUT_TOKENS=256`.
The JSON result held the API error string,
not the partial answer,
with `is_error: true`,
`subtype: "success"`,
`stop_reason: "stop_sequence"`,
`terminal_reason: "api_error"`,
and `api_error: "max_output_tokens"`:

```text
// doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md, Question five
exit status: 1; stderr empty
is_error: true
subtype: "success"
stop_reason: "stop_sequence"
terminal_reason: "api_error"
api_error: "max_output_tokens"
num_turns: 4
result: "API Error: Claude's response exceeded the 256 output token maximum.
  To configure this behavior, set the CLAUDE_CODE_MAX_OUTPUT_TOKENS environment variable."
```

A run with `CLAUDE_CODE_MAX_OUTPUT_TOKENS=64` returned the same shape with 64 in the message.
A run with `CLAUDE_CODE_MAX_OUTPUT_TOKENS=1024` returned `is_error` false,
`subtype` `success`,
`stop_reason` `end_turn`,
and `terminal_reason` `completed`,
and its `result` began mid-sentence with `...berg's` rather than the requested essay.

### Fallback model answers without a reason in JSON

[The probes record][probes record],
Question six,
ran an unknown model with `--fallback-model haiku`:

```text
// doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md, Question six
stderr:
[claude-code:unrecognized_model] {"model":"claude-nonexistent-model-9","query_source":"sdk"}
exit status: 0
is_error: false; subtype: "success"; terminal_reason: "completed"
modelUsage keys: ["claude-haiku-5-5"]
result: an answer from claude-haiku-5-5
```

The JSON held no field saying why the first model did not answer.
Only `modelUsage` named the fallback model,
and the original model name appeared in no JSON field.

## Root cause

Claude Code's own source was not read for this document,
so each root-cause step names the capture or source in this repository that shows it.

### Two size refusal shapes come from two refusal points

The [two-shapes record][two-shapes record] labels shape one "Claude Code refuses before it sends",
and labels shape two "the request is sent and the API refuses it".
Probe four of the [probes record][probes record] records a nine-megabyte standard input for `--model haiku`
returning after 466 ms with cost zero,
exit status 1,
`terminal_reason` `blocking_limit`,
and no size in its result.
The two-shapes record's triggers agree with that split:
the shape without sizes appeared with filler or a conversation under a one-sentence system prompt,
while the shape with sizes appeared with the reviewer's arguments and a 2,219,715-character conversation.

Shape one's result states no count,
so a caller cannot scale a next fit from it.
Shape two's result states the request at `~751246 tokens` against `limit 200000`,
both estimates,
so a fit from that ratio can still exceed the real limit.

Before the built server was mended,
it read shape two as a failure of the model,
asked no other model because the list held one,
cut nothing,
and answered that no reviewer model answered.
Its ledger line said `reviewer-exhausted` after 1.1 s ([the two-shapes record][two-shapes record]).
The capture disproves that reading:
shape two carries `terminal_reason` `prompt_too_long`,
`api_error_status` 400,
and a result that names both sizes.

### A plan usage limit arrives as an API error

The plan-limit refusal carries `terminal_reason` `api_error`,
`api_error` `usage_limit_reached`,
`api_error_status` 429,
and `api_error_type` `rate_limit_error`,
and its result names a reset time
([the measurements record][measurements record],
"The plan-limit refusal").
The same record says the reviewer run reads this refusal as a failure of that model,
so the server asks the next model of its list and names the reason in the answer's last line.
The reset time is withheld there because reset times the harness gives are not reliable.

### An output limit can look like a completed run

At `CLAUDE_CODE_MAX_OUTPUT_TOKENS=256` and 64,
the result held the API error string,
with `terminal_reason` `api_error` and `api_error` `max_output_tokens`
([the probes record][probes record],
Question five).
At `CLAUDE_CODE_MAX_OUTPUT_TOKENS=1024`,
the same record saw `is_error` false,
`stop_reason` `end_turn`,
`terminal_reason` `completed`,
and a result that began mid-sentence.
The record leaves the threshold and why the 1024 run reported completion open.

### A fallback model leaves no JSON reason

For an unrecognized first model,
Claude Code answers as the fallback model and writes the reason on standard error,
while JSON carries no reason field and no original model name
([the probes record][probes record],
Question six).
Local endpoint stand-ins in the same question are stand-ins only:
a simulated 529 fell back after retries,
and a simulated 429 with `CLAUDE_CODE_MAX_RETRIES=1` made two requests and no fallback request,
with standard error empty and JSON explaining no reason.
The probe record states that those two cases are stand-ins,
not evidence about the real provider's refusal messages.

## Verification

Version under test:
Claude Code 2.1.353 (`claude --version`),
captured on 2026-12-20 with `--model claude-haiku-4-5` for the size captures,
whose context window the same program reported as 200000
([the two-shapes record][two-shapes record]).
Every observation in this section is a recorded capture;
this document did not re-run it.

### Harness

The reviewer arguments of shape two are the harness,
with `advisor-system-prompt.txt` holding `ADVISOR_SYSTEM_PROMPT` from
`package/advisor/reviewer-prompt/src/reviewer-prompt.ts`,
as the probe record's runs used it:

```sh
# doc/troubleshooting/claude-code-print-json-refusal-shapes.md
# Reviewer arguments as the two-shapes record lists them; input.txt holds the serialized conversation.
claude --print --model claude-haiku-4-5 --setting-sources '' \
  --system-prompt "$(cat advisor-system-prompt.txt)" --tools '' --safe-mode \
  --strict-mcp-config --no-session-persistence --output-format json < input.txt
```

The output-limit and fallback runs of Questions five and six add these flags and variables:

```sh
# doc/troubleshooting/claude-code-print-json-refusal-shapes.md
# Output limit, from Question five of the probes record.
CLAUDE_CODE_MAX_OUTPUT_TOKENS=256 claude --print --model haiku \
  --system-prompt "$(cat advisor-system-prompt.txt)" --tools '' --safe-mode \
  --strict-mcp-config --no-session-persistence --output-format json \
  --max-budget-usd 1 < input-long.txt
```

```sh
# doc/troubleshooting/claude-code-print-json-refusal-shapes.md
# Fallback model, from Question six of the probes record.
claude --print --model claude-nonexistent-model-9 --fallback-model haiku \
  --system-prompt "$(cat advisor-system-prompt.txt)" --tools '' --safe-mode \
  --strict-mcp-config --no-session-persistence --output-format json \
  --max-budget-usd 1 < input.txt
```

### Patterns that work cleanly

- An unknown first model with `--fallback-model haiku`:
  exit status 0,
  `is_error` false,
  `terminal_reason` `completed`,
  `modelUsage` keys `["claude-haiku-5-5"]`,
  and the deciding line `[claude-code:unrecognized_model]` on standard error
  ([the probes record][probes record],
  Question six).
- `CLAUDE_CODE_MAX_OUTPUT_TOKENS=1024`:
  `is_error` false,
  `subtype` `success`,
  `stop_reason` `end_turn`,
  `terminal_reason` `completed`,
  with a result that began mid-sentence
  ([the probes record][probes record],
  Question five).

### Patterns that fail with `blocking_limit`

- 1.6 MB and 9 MB of made-up filler lines on standard input:
  exit status 1,
  `terminal_reason` `blocking_limit`,
  `api_error` `prompt_too_long`,
  `api_error_status` null,
  and a result of `Prompt is too long` with no sizes
  ([the two-shapes record][two-shapes record],
  shape one).
- The serialized text of a real conversation under a one-sentence system prompt:
  the same shape and the same missing sizes
  ([the two-shapes record][two-shapes record],
  shape one).
- Nine megabytes of filler in probe four:
  returned after 466 ms with cost zero and no sizes
  ([the probes record][probes record],
  probe four).

### Patterns that fail with `prompt_too_long` and status 400

- The reviewer's arguments with the serialized text of a real conversation of 2,219,715 characters,
  in the repository folder and in an empty folder:
  exit status 1,
  `terminal_reason` `prompt_too_long`,
  `api_error_status` 400,
  `api_error_type` `invalid_request_error`,
  `stop_reason` `stop_sequence`,
  and a result that names the request and limit as estimates
  ([the two-shapes record][two-shapes record],
  shape two).

### Patterns that fail with `usage_limit_reached` and status 429

- A one-line `claude --print --model fable` run with the reviewer's flags after the plan's Fable limit was reached:
  exit status 1,
  `terminal_reason` `api_error`,
  `api_error` `usage_limit_reached`,
  `api_error_status` 429,
  `api_error_type` `rate_limit_error`,
  and a result naming a reset time
  ([the measurements record][measurements record],
  "The plan-limit refusal").

### Patterns that fail with `max_output_tokens`

- `CLAUDE_CODE_MAX_OUTPUT_TOKENS=256` and 64 with a long-answer input:
  exit status 1,
  `is_error` true,
  `subtype` `success`,
  `stop_reason` `stop_sequence`,
  `terminal_reason` `api_error`,
  `api_error` `max_output_tokens`,
  and the API error string in `result`
  ([the probes record][probes record],
  Question five).

### Recorded stand-ins, not real provider refusals

[The probes record][probes record],
Question six,
produced these two cases from a local endpoint,
so no claim about the real provider rests on them:

```text
// doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md, Question six stand-ins
stand-in 529 overloaded for claude-haiku-5-5 with --fallback-model sonnet:
  requests: haiku, haiku, haiku, sonnet
  stderr: empty
  JSON: is_error false, subtype success, terminal_reason completed, modelUsage ["claude-sonnet-5-5"]
  --debug-file: "API error (attempt 3/11): 529 ..."

stand-in 429 rate_limit_error "Plan limit reached for this account" for haiku, CLAUDE_CODE_MAX_RETRIES=1:
  requests: haiku, haiku (no sonnet request)
  stderr: empty
  JSON: is_error true, subtype success, stop_reason stop_sequence, terminal_reason api_error,
        api_error_status 429, api_error_type rate_limit_error, modelUsage [],
        result "API Error: Server is temporarily limiting requests (not your usage limit) ·
                Plan limit reached for this account"
  --debug-file: two "API error ... 429" lines and "API rate_limit after retries"
```

## Verified workarounds

### Classify each refusal by its recorded fields

`package/advisor/claude-code-mcp/src/reviewer-output.ts` classifies the JSON result by field values
rather than by `is_error` alone.

```ts
// package/advisor/claude-code-mcp/src/reviewer-output.ts:286-291
const isApiPromptTooLongRefusal = (parsed.is_error === true)
  && (terminalReason === API_PROMPT_TOO_LONG_TERMINAL_REASON)
  && (apiErrorStatus === API_PROMPT_TOO_LONG_STATUS)
  && (apiErrorType === API_PROMPT_TOO_LONG_ERROR_TYPE);

if ((terminalReason === INPUT_TOO_LARGE_TERMINAL_REASON) || isApiPromptTooLongRefusal) {
```

Both size shapes become the `input-too-large` outcome with the result text as the reason
(`reviewer-output.ts:291-313`).
The plan-limit shape becomes `plan-limit-reached`,
with a reason that names the model and no reset time
(`reviewer-output.ts:339-358`):

```ts
// package/advisor/claude-code-mcp/src/reviewer-output.ts:345-350
if (isPlanLimitRefusal) {
  /**
   Plan-limit reason naming the model and no reset time, since reset times
   the harness gives are unreliable.
   */
  const reason = `the plan's usage limit for model ${model} is reached`;
```

`reviewer-run.ts` returns `input-too-large` to its caller at once without asking another model,
and pushes every other failed attempt,
including `plan-limit-reached` and `cut-at-output-limit`,
to `fallbacks` so the ordered model list moves to its next model
(`package/advisor/claude-code-mcp/src/reviewer-run.ts:159-190`).
The answer's final line names earlier failed models and their reasons
(`package/advisor/claude-code-mcp/src/advisor-answer-text.ts:172-176`).

Tradeoffs:
Only the exact recorded fields match.
A refusal with `is_error: true` whose fields differ becomes `error-result`,
which treats it as that model's failure and can keep the result text,
reset time included,
as the reason (`reviewer-output.ts:361-381`).
An output-limit cut is recognized only by `api_error` `max_output_tokens` or `stop_reason` `max_tokens`
(`reviewer-output.ts:315`).
The captured cuts carry `stop_reason` `stop_sequence`,
and the 1024 run carries neither field and so is not recognized as a cut.

### Read sizes from the refusal text and refit whole messages

`package/advisor/evidence-size/src/size-refusal-numbers.ts` reads the counts a refusal states,
one shape at a time,
and returns no count when the text states none
(`size-refusal-numbers.ts:66-74`,
`:134-158`).
The Claude Code shape-two entry reads the request size and the limit,
not the conversation size that follows them:

```ts
// package/advisor/evidence-size/src/size-refusal-numbers.ts:69-74
// Claude Code's API refusal after sending: "Prompt is too long · the request is
// ~751246 tokens (limit 200000) but this conversation is only ~555416 tokens ...".
// Capture: `doc/handover/claude-code-mcp-advisor-grilling-evidence/two-shapes-of-a-size-refusal-from-claude-print.txt`,
// shape two, 2026-12-20. The first count is the request size and the
// parenthesised count is the limit, not the conversation size after them.
/the request is ~?(?<sent>[\d,]+) tokens? \(limit (?<limit>[\d,]+)\)/iu,
```

`package/advisor/claude-code-mcp/src/advisor-review-with-fitting.ts` then picks the next fit.
When the refusal states both sizes,
it scales the refused characters by the stated limit over the stated request size,
leaving a tenth of that room unused because both counts are estimates
(`advisor-review-with-fitting.ts:47-56`,
`:152-178`).
When the refusal states no room,
it halves the previous fit's characters;
a reported context window bounds the room at one character per token,
and `fitWholeMessages` keeps whole messages from both ends around one omission marker
(`advisor-review-with-fitting.ts:380-430`).
Every attempt shares the call's deadline and signal.

Tradeoffs:
The stated ratio is estimated from two token counts,
so the tenth left unused guards against overrun at the cost of sending less text than the limit might allow.
A refusal that states no sizes needs repeated halving,
each attempt costing a process run and a request.
When no whole-message fit fits the next room,
the call returns `too-large` rather than cutting inside a message
(`advisor-review-with-fitting.ts:411-429`).
A refusal wording that matches no shape returns no sizes and takes the halving path
(`size-refusal-numbers.ts:134-158`).

## What does not work

- **Treating every `is_error: true` result as a failure of the model.**
  The server did that with shape two before it was mended:
  it asked no other model because the list held one,
  cut nothing,
  and answered that no reviewer model answered,
  with `reviewer-exhausted` in the ledger
  ([the two-shapes record][two-shapes record]).
  The shape is a size refusal with status 400 and a result naming both sizes.
- **Reading sizes from shape one.**
  Its result is only `Prompt is too long`,
  so `sizeRefusalNumbers` returns no count for it
  ([the two-shapes record][two-shapes record],
  shape one;
  `package/advisor/evidence-size/src/size-refusal-numbers.ts:134-158`).
- **Relying on `--fallback-model` for a plan limit.**
  The real plan-limit refusal is handed to the server's next model in its ordered list,
  as the measurements record states,
  while the simulated 429 in Question six made no fallback request within two attempts
  ([the measurements record][measurements record];
  [the probes record][probes record],
  Question six).
- **Reading JSON alone for a fallback reason.**
  The unknown-model capture carries no reason field and no original model name in JSON;
  only `modelUsage` names the fallback,
  and the reason appears on standard error
  ([the probes record][probes record],
  Question six).
  The simulated 529 and 429 put their reason only in the debug file.
- **Quoting a reset time in the plan-limit answer.**
  Reset times the harness gives are not reliable,
  so the repository's reason names the model and no reset time
  ([the measurements record][measurements record];
  `package/advisor/claude-code-mcp/src/reviewer-output.ts:347-350`).
- **Detecting every output-limit cut by `is_error` or the recorded stop reason.**
  The 64 and 256 runs carry `stop_reason` `stop_sequence`,
  and the 1024 run reported `is_error` false,
  `stop_reason` `end_turn`,
  and `terminal_reason` `completed` with a mid-sentence result
  ([the probes record][probes record],
  Question five).

## Upstream filing decision

`.out-of-scope/claude-code-upstream-bugs.md` covers this tool.
It says "This project does not file or track Claude Code bugs as GitHub issues",
and its prescribed handling is to document the defect in `doc/troubleshooting/<topic>.md`
and skip a GitHub tracking issue.
So the six-constraint check is not run,
and no draft issue is kept.
This document records the raw output shapes,
the repository's handling,
and the limits of each name given here.

[two-shapes record]: ../handover/claude-code-mcp-advisor-grilling-evidence/two-shapes-of-a-size-refusal-from-claude-print.txt
[measurements record]: ../handover/claude-code-mcp-advisor-grilling-evidence/measurements-of-the-reviewer-on-recorded-long-sessions.md
[probes record]: ../handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md
