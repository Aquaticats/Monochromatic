# Probes of what the reviewer run is sent and how it answers

These records answer the reviewer-run questions for [the planning document](../../planning/claude-code-mcp-advisor.md)
and [the interview record](../claude-code-mcp-advisor-grilling.md).
The reviewer command under test is the one under "Starting the reviewer" in the planning document.
All runs used Claude Code `2.1.353` (`claude --version`).
Session ids,
tool ids,
socket paths,
tokens,
the owner's email address and the path of the additional working folder are left out of this record.

Who ran them:
an autonomous probe agent in the main checkout,
on 2026-12-20 from 11:04 to 11:18 (-05:00).
Who checked them:
no one yet.
Status:
unapproved and non-final;
the runs and what they showed are recorded here,
and the open points are named under each question.

## Method, 2026-12-20T11:17:49-05:00

Every run started in a folder of its own inside the run's scratch folder,
with every variable whose name starts with `CLAUDE` unset first,
and with `--max-budget-usd 1`.
Because of that unset,
the inherited `CLAUDE` variables that the long-conversation reviewer reported are not tested here.
The system prompt was `ADVISOR_SYSTEM_PROMPT` from `package/agent-harness-shared/advisor/src/constants.ts`,
copied to `advisor-system-prompt.txt`.
The usual input was a short serialized text with a focus question,
and the long-answer input asked for an essay of many words.

Two kinds of run gave evidence:

- Request capture:
  a local HTTP endpoint was given as `ANTHROPIC_BASE_URL` for a run of the reviewer command.
  The endpoint saved the JSON body the CLI sent and answered with a canned reply.
  The saved request is what the CLI sent (real invocation,
  producer-side capture);
  the canned reply is a stand-in,
  and no claim about an answer rests on a capture run.
- Real API run:
  the same command without a local endpoint,
  with `--output-format json`.
  Its `result`,
  `usage`,
  `modelUsage`,
  `is_error`,
  `subtype`,
  `stop_reason` and `terminal_reason` are the JSON result's own fields (real invocation).

Each question's command section omits the running folder's absolute path,
which was a fresh folder under the run's scratch folder.

## Question one, what the reviewer run's prompt holds, 2026-12-20T11:07:10-05:00

Command (request capture,
real invocation):

```sh
# doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md
ANTHROPIC_BASE_URL=http://127.0.0.1:<port> timeout 120 claude --print --model haiku \
  --system-prompt "$(cat advisor-system-prompt.txt)" --tools '' --safe-mode \
  --strict-mcp-config --no-session-persistence --output-format json --max-budget-usd 1 \
  < input.txt > out.json 2> stderr.txt
```

Deciding lines from the captured request body:

```text
system block lengths: [74, 62, 531]
system[1]: You are a Claude agent, built on Anthropic's Claude Agent SDK.
tools: [{"type": "advisor_20260301", "name": "advisor", "model": "claude-fable-5-2"}]
messages roles: ["user", "system"]
user message blocks:
  <system-reminder> ## Auto mode rules ... </system-reminder>
  <system-reminder> ... # userEmail ... </system-reminder>
  the input text
system-role message:
  # Environment
  ... Additional working directories: ... (one entry, value withheld)
  ...
  # Advisor Tool
  You have access to an `advisor` tool backed by a stronger reviewer model. ...
```

Items beyond the reviewer prompt and the input,
each in the request the CLI sent (request capture,
real invocation):

- Built-in advisor tool and guidance:
  present.
  The `tools` array holds the server-side `advisor` tool,
  and the system-role message holds the text headed `# Advisor Tool`.
- Owner's auto-mode deny rules:
  present.
  A user-message system reminder is headed `## Auto mode rules` and lists denied tool calls.
- Owner's email address:
  present.
  A user-message system reminder holds `# userEmail`;
  its value is withheld here.
- Additional working folder:
  present.
  The environment block lists `Additional working directories:`;
  its path is withheld here.
- Environment block:
  present.
  It is a message with role `system` after the user message,
  headed `# Environment`,
  and names the working directory,
  the git-repository flag,
  platform,
  shell,
  budget and date.
- Line naming the Claude Agent SDK:
  present.
  It is `system[1]`,
  quoted in the deciding lines of Question one.
- The reviewer prompt itself is `system[2]` (531 characters,
  matching `ADVISOR_SYSTEM_PROMPT`).
  A third system block,
  `system[0]` (74 characters),
  holds an `x-anthropic-billing-header` line.

This settles that for `haiku` with the reviewer flags,
every item the long-conversation reviewer reported reaches the request (request capture).
It leaves open whether the long-conversation run had identical settings and inherited `CLAUDE` variables,
which these runs unset.

## Question two, what removes which item, 2026-12-20T11:08:24-05:00

Commands (request captures,
real invocations,
one candidate per run):

```sh
# doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md
CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1 claude --print --model haiku \
  --system-prompt "$(cat advisor-system-prompt.txt)" --tools '' --safe-mode \
  --strict-mcp-config --no-session-persistence --output-format json --max-budget-usd 1 < input.txt

claude --print --model haiku --setting-sources '' \
  --system-prompt "$(cat advisor-system-prompt.txt)" --tools '' --safe-mode \
  --strict-mcp-config --no-session-persistence --output-format json --max-budget-usd 1 < input.txt

claude --print --model haiku --exclude-dynamic-system-prompt-sections \
  --system-prompt "$(cat advisor-system-prompt.txt)" --tools '' --safe-mode \
  --strict-mcp-config --no-session-persistence --output-format json --max-budget-usd 1 < input.txt

env -i HOME="$HOME" PATH="$PATH" TERM="$TERM" XDG_RUNTIME_DIR="$XDG_RUNTIME_DIR" LANG="$LANG" \
  ANTHROPIC_BASE_URL=http://127.0.0.1:<port> \
  claude --print --model haiku --system-prompt "$(cat advisor-system-prompt.txt)" --tools '' \
  --safe-mode --strict-mcp-config --no-session-persistence --output-format json --max-budget-usd 1 < input.txt
```

Each capture also carried the local endpoint variable;
`--setting-sources` was tried with `''`,
`project`,
`local` and `user`.
Deciding lines:

```text
baseline:                         tools holds advisor; guidance, auto-mode rules, email, additional dir present
CLAUDE_CODE_DISABLE_ADVISOR_TOOL: tools: []; no # Advisor Tool; all other items still present
--setting-sources '':             tools: [];
                                  no # Advisor Tool; no ## Auto mode rules; no Additional working directories;
                                  # userEmail, # Environment and SDK line present
--setting-sources project:        same removals as empty list
--setting-sources local:          same removals as empty list
--setting-sources user:           all items present
--exclude-dynamic-system-prompt-sections: request text identical to baseline (only working-directory path differs)
minimal environment:              request text identical to baseline except the Shell line lacks "(login shell: fish)"
```

What each candidate removes (request captures,
real invocations):

- `CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1` removes the built-in advisor tool and its `# Advisor Tool` guidance,
  and removes no other listed item.
- `--setting-sources` with an empty list,
  `project` or `local` removes the advisor tool and guidance,
  the auto-mode deny rules and the additional working folder,
  and leaves the email address,
  environment block and Claude Agent SDK line.
  `--setting-sources user` kept every item,
  so the removed items came from the user settings source.
  The environment block's `Shell:` line also changed from a bash annotation to zsh in those runs.
- `--exclude-dynamic-system-prompt-sections` removes none of the listed items;
  `claude --help` says it is ignored with `--system-prompt` (producer's help text).
- An environment holding only `HOME`,
  `PATH`,
  `TERM`,
  `XDG_RUNTIME_DIR` and `LANG`,
  plus the capture endpoint variable,
  removes none of the listed items;
  the only text change is the missing login-shell annotation on the `Shell:` line.

This settles which single candidate removes which reported item for `haiku` under the reviewer flags (request capture).
It leaves open fable and opus,
and any way to remove the email address,
environment block and SDK line with these flags.

## Question three, the built-in advisor on haiku and sonnet, 2026-12-20T11:08:03-05:00

Commands (request captures,
real invocations,
each with and without the variable):

```sh
# doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md
claude --print --model haiku --system-prompt "$(cat advisor-system-prompt.txt)" \
  --tools '' --safe-mode --strict-mcp-config --no-session-persistence \
  --output-format json --max-budget-usd 1 < input.txt
claude --print --model sonnet --system-prompt "$(cat advisor-system-prompt.txt)" \
  --tools '' --safe-mode --strict-mcp-config --no-session-persistence \
  --output-format json --max-budget-usd 1 < input.txt
# and the same two commands with CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1 exported first
```

Deciding lines:

```text
model haiku, no variable:
  tools: [{"type": "advisor_20260301", "name": "advisor", "model": "claude-fable-5-2"}]; # Advisor Tool present
model sonnet, no variable:
  tools: [{"type": "advisor_20260301", "name": "advisor", "model": "claude-fable-5-2"}]; # Advisor Tool present
either model, variable:    tools: []; no # Advisor Tool
stream-json init event:    "tools":[] while the captured request tools array held advisor
```

The captured request names `claude-haiku-5-5` for `haiku` and `claude-sonnet-5-5` for `sonnet`.
So the built-in advisor is attached to a reviewer run on both models without the variable,
and gone from the request's tool list with the variable (request captures,
real invocations).
The `stream-json` init event's `tools` field was empty in a run whose request carried the advisor tool,
so the request's `tools` array and `# Advisor Tool` guidance decide this question,
not the init event.
This settles haiku and sonnet;
it leaves open fable and opus.

## Question four, a folder holding CLAUDE.md and a Git repository, 2026-12-20T11:09:08-05:00

Commands (one set in an empty folder,
one in a fresh folder that was a Git repository holding `CLAUDE.md`):

```sh
# doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md
claude --print --model haiku --system-prompt "$(cat advisor-system-prompt.txt)" \
  --tools '' --safe-mode --strict-mcp-config --no-session-persistence \
  --output-format json --max-budget-usd 1 < input.txt
```

The `CLAUDE.md` fixture held the marker line `Project rule marker PROJECT_RULE_MARKER_HERON`.
The captured request diff between the empty and Git folders held only these two changed lines (request captures,
real invocations):

```text
- - Primary working directory: <empty run folder>
- - Is a git repository: false
+ - Primary working directory: <git run folder>
+ - Is a git repository: true
```

`PROJECT_RULE_MARKER_HERON` was absent from every captured request in both folders.
The JSON results reported these input token fields (real API runs):

```text
empty round A: input_tokens 2, cache_creation_input_tokens 1100, cache_read_input_tokens 1668, total 2770
git round A:   input_tokens 2, cache_creation_input_tokens 1122, cache_read_input_tokens 1668, total 2792
empty round B: input_tokens 2, cache_creation_input_tokens 1123, cache_read_input_tokens 1668, total 2793
git round B:   input_tokens 2, cache_creation_input_tokens 1122, cache_read_input_tokens 1668, total 2792
```

This settles that under `--safe-mode` the fixture `CLAUDE.md` did not reach the request,
and that the Git repository changed only two environment lines,
the working-directory path and the git-repository flag (request capture,
real invocation).
The JSON input totals ranged from 2770 to 2793 across both folders,
with empty and Git differing by 22 tokens in round A and by one token the other way in round B,
so the reported input token count does not distinguish the two folders at this resolution (real API runs).
It leaves open the request without `--safe-mode`,
where the CLI's own documentation says found `CLAUDE.md` files load.

## Question five, an answer cut by an output limit, 2026-12-20T11:10:26-05:00

Command (real API run,
with a long-answer input):

```sh
# doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md
CLAUDE_CODE_MAX_OUTPUT_TOKENS=256 claude --print --model haiku \
  --system-prompt "$(cat advisor-system-prompt.txt)" --tools '' --safe-mode \
  --strict-mcp-config --no-session-persistence --output-format json --max-budget-usd 1 \
  < input-long.txt > out.json 2> stderr.txt
```

Deciding lines from the JSON result and exit status:

```text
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
`stop_reason` `end_turn` and `terminal_reason` `completed`,
and its `result` began mid-sentence with `...berg's` rather than the requested essay.

This settles that at output limits 64 and 256 the JSON result holds the API error string,
not the partial answer,
with `is_error` true,
`subtype` `success`,
`stop_reason` `stop_sequence` and `terminal_reason` `api_error` (real API runs).
It leaves open the threshold and why the 1024 run reported completion and a mid-sentence `result`.

## Question six, first model unavailable with a fallback, 2026-12-20T11:11:10-05:00

Command (unknown model,
real API run):

```sh
# doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md
claude --print --model claude-nonexistent-model-9 --fallback-model haiku \
  --system-prompt "$(cat advisor-system-prompt.txt)" --tools '' --safe-mode \
  --strict-mcp-config --no-session-persistence --output-format json --max-budget-usd 1 \
  < input.txt > out.json 2> stderr.txt
```

Deciding lines for the unknown model name:

```text
stderr:
[claude-code:unrecognized_model] {"model":"claude-nonexistent-model-9","query_source":"sdk"}
exit status: 0
is_error: false; subtype: "success"; terminal_reason: "completed"
modelUsage keys: ["claude-haiku-5-5"]
result: an answer from claude-haiku-5-5
```

The JSON held no field saying why the first model did not answer;
only `modelUsage` named the fallback model,
and the original model name appeared in no JSON field (real API run).
Standard error named the unknown model in the deciding line of Question six,
and also printed an `Advisor disabled` warning for the unknown base model.

No real plan-limit refusal or provider refusal was produced in this run.
The only refusals tried were local endpoint stand-ins for an unavailable first model:

```text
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

Those two cases are stand-ins produced by a local endpoint,
not evidence about the real provider's refusal messages.
In them standard error was empty and the JSON explained no reason;
only the debug file recorded the 529 and 429 errors.
This settles that the unknown-model case falls back to `haiku`,
with the reason on standard error and no reason in JSON (real API run),
and that a simulated 529 falls back after retries,
while a simulated 429 does not fall back within two attempts (stand-ins).
It leaves open a real plan-limit or provider refusal,
which could not be produced without exceeding the probe budget or exhausting the account's limits.

## Question seven, the second runs, 2026-12-20T11:09:35-05:00

Commands were the question one capture and real command repeated in a fresh folder,
and the question four empty-folder and Git-folder real commands repeated in two fresh folders.
Deciding differences between the first and second runs:

```text
question one prompt diff: only the working-directory path,
  plus a <total_tokens> line present in the first request and absent in the second
question one JSON: first total input 2788, repeat 2790;
  first output 711, repeat 900; first cost 0.00059598, repeat 0.00069088
question four prompt diff: only the working-directory path in both rounds
question four JSON totals: round A empty 2770, git 2792; round B empty 2793, git 2792
```

All listed prompt items were present in both question one runs and in both question four rounds.
The `<total_tokens>` line,
the output token counts,
the answer wording and the cost varied between runs,
while the listed prompt items and the request shape stayed the same.
Because that line was present in the first question one capture and absent in the repeat with the same flags,
no question two difference was attributed to it.
This settles that the reported prompt items reproduced across the pairs (request captures,
real invocations);
it leaves open the cause of the `<total_tokens>` line appearing once,
and the cause of the input token spread (real API runs).

## What these runs say about Starting the reviewer, 2026-12-20T11:17:49-05:00

Confirmed:

- `--system-prompt` makes the reviewer prompt a system block but does not make the prompt the server's alone;
  the SDK line sits in another system block and the auto-mode rules,
  email and environment block arrive in messages (request captures).
- Without `CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1`,
  a reviewer run on `haiku` and on `sonnet` is sent the built-in `advisor` tool and its `# Advisor Tool` guidance;
  with the variable both are gone (request captures).
  This verifies the attached side that the planning document called proposed and unverified for the tool list.
- The unrecognized-model shell run with `--fallback-model haiku` is answered by `claude-haiku-5-5`,
  and standard error names `unrecognized_model` (real API run).
- Standard error and JSON do not state why a first model failed once a failure is not the unknown-model case;
  the unknown-model reason is only on standard error (real API run and local stand-ins).
- `--strict-mcp-config` runs sent no MCP servers in the request or init event (request capture and stream-json init).

Contradicted or narrowed:

- "No tools for the reviewer" holds for client tools but not for the model's tool list:
  the request still carries the server-side built-in advisor tool under `--tools ''`,
  until the variable disables it (request captures).
- "Which flags or variables keep the owner's settings out is unknown" is narrowed:
  `--setting-sources` with an empty,
  `project` or `local` list removed the auto-mode rules,
  the additional working folder and the advisor tool and guidance,
  while the email address,
  environment block and SDK line remained;
  the minimal environment and `--exclude-dynamic-system-prompt-sections` removed none of those items (captures).
  A single flag that removes the remaining items was not found.
- The project-folder unknown is covered for a throwaway Git repository holding `CLAUDE.md`:
  under `--safe-mode` the file did not reach the request,
  and only the working-directory and git-repository environment lines changed (request captures,
  real runs).

Left open:

- fable and opus reviewer runs,
  inherited `CLAUDE` session,
  socket and token variables,
  and the marker variable of the recursion guard;
- `--no-session-persistence` file effects,
  which no run here inspected;
- `--effort` levels and the deadline measurement;
- the folder the advisor server passes through `CLAUDE_PROJECT_DIR`,
  since every run here chose its own working folder;
- why JSON input totals varied by up to 23 tokens on identical requests,
  and why the `<total_tokens>` line was present in the first request only;
- a real plan-limit refusal,
  and any real provider refusal beyond the unknown model name.
