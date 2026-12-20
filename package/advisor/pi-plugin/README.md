# Pi Advisor

Pi Advisor adds an `advisor` tool and `/advisor` command to Pi.
It sends a captured conversation snapshot to reviewers selected from the current effective Pi model scope.
Default calls recover serially from failures;
explicitly enabled overlap collects completed reviews together within a bounded grace period.
Default selection is not a guarantee of review quality.

This differs from Claude Code Advisor.
Claude Code uses an Anthropic server-side beta tool.
Pi Advisor is a local Pi extension,
works across providers,
and calls the secondary model through Pi's model registry.

The calling-model guidance text `MAIN_MODEL_GUIDANCE_PREFIX` lives in
`src/main-model-guidance-prefix.ts` in this package,
moved from the shared core on 2026-12-20,
and `src/index.ts` imports `truncateContext` from
`@monochromatic-dev/advisor-evidence-size/ts`.

## Pi dependency trust

PJO:
Minimize Pi dependencies,
including in Pi and DSH integrations.
Pi's dependency hygiene and code quality have not been cleared for high trust.

`pants --no-pantsd export-codegen //package/advisor/pi-plugin:verify.source-lint` checks every source file with the normal lint rules.
It provides a bounded source check when TypeScript's native semantic worker crashes during
whole-package discovery of task or bundler configuration files.
The ordinary lint task remains unchanged;
see the [verification limit](../../../doc/troubleshooting/oxlint-typescript-semantic-bridge-epipe-teardown.md).

## Install

Build the package,
then load the extension from package settings or the CLI:

```json
{
  "packages": ["./package/advisor/pi-plugin"]
}
```

```bash
pi --extension ./package/advisor/pi-plugin/dist/final/node/index.mjs
```

## Tool usage

Use empty params to start with the scoped model with the highest expected Advisor call cost,
excluding the current main model when another scoped model is available.
Failures can move the call to another scoped model:

```json
{}
```

Use a focused question when the main model wants Advisor to answer a specific uncertainty,
not only provide general review feedback:

```json
{ "question": "Did I miss any verification before declaring this done?" }
```

Use an explicit scoped model slug when a specific reviewer model is needed,
including when you intentionally want the current main model:

```json
{ "model": "anthropic/claude-opus-4-7" }
```

Combine both fields when the question should go to a specific model:

```json
{
  "model": "anthropic/claude-opus-4-7",
  "question": "Which assumption in this plan is weakest?"
}
```

Accepted explicit forms are:

- canonical slug:
   `provider/modelId`;
- bare `model.id`,
   only when unique inside the effective scope;
- `model.name`,
   only when unique inside the effective scope.

Advisor throws when a slug is ambiguous,
unknown,
or present in the global registry but outside the effective scope.
The error lists matching or allowed scoped slugs.

## Slash commands

- `/advisor`:
   run an immediate review with the default non-current scoped model when available.
- `/advisor <slug>`:
   run an immediate review with a specific scoped model.
- `/advisor status`:
   show enablement,
   scope source,
   scoped-model count,
   default model,
   config paths,
   serial recovery,
   overlap enablement,
   collection timing,
   and billing uncertainty.
- `/advisor off`:
   disable Advisor for the current session and remove the tool from active tools.
- `/advisor on`:
   re-enable Advisor for the current session.

There is no `/advisor set` command.
Persistent model overrides would bypass scoped tool-parameter selection.

## Configuration

Global config path:

```text
~/.pi/agent/extensions/pi-advisor.json
```

Project config path:

```text
.pi/extensions/pi-advisor.json
```

Example:

```json
{
  "enabled": true,
  "timeoutMs": 600000,
  "hedgingEnabled": false,
  "collectionGraceMs": 30000,
  "maxAdvisorOutputTokens": 32000,
  "includePriorAdvisorResults": true,
  "systemPrompt": "Focus on test coverage gaps and incorrect assumptions."
}
```

`timeoutMs` bounds one complete Advisor operation,
including local preparation,
failure fallback,
bounded no-text recovery,
and collection.
The original deadline is never reset.
Caller cancellation ends the operation;
deadline expiry returns already-collected usable reviews or fails if none exists.

`hedgingEnabled` defaults to `false`.
Enabling it requires an explicitly configured `hedgeDelayMs`.
`collectionGraceMs` defaults to `30000`.
These scheduling durations and `timeoutMs` must be positive integers no greater than `2147483647`.
Project configuration can disable overlap without erasing an inherited launch delay.

For example,
this explicitly opts into overlap after a configured launch delay:

```json
{
  "hedgingEnabled": true,
  "hedgeDelayMs": 60000,
  "collectionGraceMs": 30000
}
```

The example launch delay is a configuration value,
not a measured latency optimum.

`maxAdvisorOutputTokens` defaults to `32000`.
Advisor requests that response budget,
clamped to each selected endpoint's advertised `maxTokens`;
a route advertising a non-positive capacity receives the configured budget.
Every scoped model stays selectable.

`maxContextChars` is optional.
When omitted,
Advisor derives the serialized-context budget from the selected model's context budget.
When present,
it caps the model-derived budget.
Advisor starts from Pi's compaction-aware context entries,
so messages summarized by the latest compaction are not resent.
Pi-loaded project context files are captured separately from
`before_agent_start.systemPromptOptions` and retained across automatic
compact-and-continue runs that do not emit another prompt event.
The snapshot is replaced authoritatively on each later agent run and cleared at the session boundary.
Manual `/advisor` calls read current prompt options directly after pending work settles.

Project context is JSON-encoded and appended to the Advisor system prompt,
so `AGENTS.md`,
global context,
and ancestor context instructions remain available even when conversation
messages containing earlier file reads were compacted.
The selected model's context budget includes this expanded system prompt.

Project config overrides global values whole,
so a project `defaultReviewerModel` replaces the global string or array completely.
`defaultReviewerModel` is optional and user config only;
it is either a string or an ordered array of strings.
A string keeps the existing configured-reviewer behavior.
An array restricts the initial reviewer and every serial fallback and overlap to its entries in array order,
skips unresolvable or capacity-ineligible entries with their reasons in the selection reason,
and fails when no entry can answer,
including an empty array.
An explicit `model` tool argument or `/advisor <slug>` remains exact and wins over the array.
Preference ranking is not configurable here.
The initial model comes from empty params or the explicit `model` tool parameter;
default failure recovery remains constrained by the operation's scoped candidates.

## Default recovery and bounded collection

Without overlap,
default calls try candidates serially until a usable review arrives,
candidates are exhausted,
or the original deadline expires.
With overlap enabled,
the launch delay starts with the first logical reviewer call,
including authentication.
If that review is unfinished when the delay expires,
another candidate can start.
At most two logical reviewer calls are active,
including their authentication and preparation.
Failures before any usable review can be replaced by untried candidates within the same deadline.
Prefer a different provider for the alternate;
another model on the same provider is allowed when no different-provider candidate remains.

After the first usable review arrives:

- Stop starting replacements or retries.
- Give every already-started reviewer,
   including one still authenticating,
   the configured collection grace.
- Return all usable completed reviews together when those calls settle.
- At the earlier of grace expiry and the original deadline,
   request cancellation of remaining calls and return the usable reviews collected so far.
- Do not extend the wait to obtain cancellation acknowledgement.

A successful `stop` or `length` response with non-whitespace visible text is operationally usable.
Length-limited output is labelled.
This does not assess semantic review quality.
Provider errors,
independent provider aborts,
deferred responses,
and unavailable tool-use outcomes are not usable reviews.
A successful empty response is asked again once on the same model,
but only before any usable review exists,
and only when a lower level exists,
because that level is the only difference between the two requests.
An endpoint advertising no lower level is not asked twice.
One provider-native retry covers a transient transport failure,
HTTP 408,
HTTP 409,
HTTP 429,
and every HTTP 5xx,
of a single request.
A server's stated retry delay is bounded by the time the operation has left.
Authentication,
quota,
billing,
provider abort,
caller cancellation,
and unavailable tool-use outcomes are never recovered by a second request.
Recovery dispatches remain visible to the operation ledger,
which names the reason,
the attempt,
and the reasoning level of each request.

Explicit model requests remain exact:
no cross-model fallback and no overlap,
even when overlap is enabled globally.

## Exhausted-credit providers

Advisor detects supported credit-exhaustion diagnostics from failed requests just in time.
It does not query balances before dispatch.
After observing exhausted credits,
it excludes every model on that registered provider for the current operation.
The dispatch gate checks again after authentication,
so a request still preparing cannot bypass a newly discovered exclusion.
Other providers remain eligible.

Already-running requests are not discarded merely because another request reported exhausted credits.
Their usable results can still be collected.
The provider exclusion is not persisted into the next Advisor call.
A generic HTTP 402 or unrelated payment error is not sufficient evidence of exhausted credits.

## Accounting and progress

Tool progress contains model identities,
attempt states,
context sizes,
reasoning level names,
recovery reasons,
elapsed time,
remaining timing bounds,
and the scheduling decision that started an attempt.
A recovery reason names why a request was sent:
an endpoint's first request,
the same endpoint asked one reasoning level down after an answer with nothing visible,
or the same endpoint asked again with evidence short enough for its refusal.
The scheduling decision is the fact no recovery reason can carry.
A fallback to another model and an overlapping reviewer both send their own endpoint's first request,
which is why a recovery reason names neither.
The scheduler records it on the attempt it starts,
and the row prints it only where the recovery reason does not already say it:
a fallback after an attempt left nothing usable,
or an overlapping reviewer the launch delay started.
The final collapsed result names the same decisions,
so the transient row is not the only place they appear.
Partial updates exclude provider diagnostics,
serialized evidence,
and review text.
Final results retain the operation ledger and display every attempted model.

Probe of the rule above,
measured on this branch with `pants --no-pantsd export-codegen //package/advisor/pi-plugin:verify.host`:
a fallback reads `fallback to this model`,
an empty answer's retry reads `recovery=no-text-lower-reasoning`,
and a provider that never answers leaves a row naming `fixture-credit/a attempt 1: running`
with its remaining deadline.

The ledger records one immutable entry per provider request.
An attempt holds the requests it sent.
A model asked again with shorter evidence after refusing a request for its size keeps both requests:
the refused one with its own sizes,
terminal state,
diagnostic,
and usage,
and the one that replaced it.
An attempt that never reached a provider records no request.

Aggregate usage sums each request's latest available usage once.
Reasoning tokens are a subset of output tokens,
not another contribution to total tokens.
Successful and failed tool results expose aggregate nested usage through Pi's top-level tool usage field.
Failed operations also persist a `pi-advisor.operation` entry.
Slash-command successes retain the same ledger and aggregate in custom-message details;
failures retain them in a custom operation entry.

Usage from a cancelled or failed call can be incomplete.
Cancellation requests do not guarantee remote termination or prevent billing.
The completed reviewer set is nondeterministic when overlap is enabled.

## Effective scoped model set

Advisor resolves scope in this order:

1. Live scoped models from Pi extension context,
    if Pi exposes them.
2. Startup `--models` patterns from `process.argv`.
3. Merged Pi `enabledModels` settings from global and project settings.
4. `ctx.modelRegistry.getAvailable()` when no restricted scope exists.

Advisor keeps every scoped entry regardless of its endpoint's advertised `maxTokens`.

Pi 0.74 does not expose live session-only `/scoped-models` changes in the typed extension context.
Advisor probes for a future runtime API,
but first delivery reconstructs startup and settings scope when that API is absent.
Exact live `/scoped-models` support needs a Pi API such as `ctx.getScopedModels()`.

## Default model ranking

For `advisor({})`,
Advisor removes the current main model from default candidates when another scoped model remains,
estimates input tokens for the serialized request,
and computes:

```text
expectedCost = inputTokens * model.cost.input + maxAdvisorOutputTokens * model.cost.output
```

Cache prices are ignored.
Ties break by higher output cost,
higher input cost,
larger context window,
then canonical slug lexical order.

## Reasoning effort

Every Advisor call uses the highest reasoning level below `max` advertised by the selected model.
Models without extended levels use `high`.
Models that advertise `xhigh` use it,
while models that advertise `max` without `xhigh` remain at `high`.
Advisor never requests `max` or a later level because `max` calls frequently time out.
Non-reasoning models receive no reasoning option.
Advisor passes the selected level through pi-ai's unified simple API,
which maps it to each provider's request format.

After a successful answer with nothing visible,
Advisor asks the same model again one supported level lower,
keeping the evidence and the deadline unchanged.
A refusal for size re-asks at the same level,
because only the evidence changed.
An endpoint advertising no level below the first one is not asked twice.

## Privacy and cost

Advisor sends the serialized conversation and Pi-loaded project context to every attempted reviewer,
including failure fallbacks and overlapping calls.
That can include prompts,
tool calls,
tool results,
edits,
command output,
compaction summaries,
global context files,
ancestor context files,
absolute context-file paths,
and repository `AGENTS.md` contents.
Each Advisor call can incur provider cost for the selected model.

## Troubleshooting

### Empty scope

`advisor: no scoped models with configured auth` means no scoped model has usable auth.
Check `--models`,
`enabledModels`,
`/scoped-models`,
and provider login.

### Ambiguous slug

A bare id or display name matched more than one scoped model.
Use a canonical `provider/modelId` slug from the error's matching scoped slugs.

### Out-of-scope slug

The requested model exists globally but is not in the effective scope.
Change the tool argument to one of the error's allowed scoped slugs,
or change Pi model scope before starting the session.

### Missing auth

Auth errors come from `ctx.modelRegistry.getApiKeyAndHeaders()`.
Log in to the provider or configure the provider's API key in Pi.

### Output capacity

Advisor requests `maxAdvisorOutputTokens`,
clamped to the selected endpoint's advertised `maxTokens`.
Every scoped model remains selectable regardless of its advertised output capacity.

### Context truncation

Advisor derives an effective serialized-context budget from the selected model's context budget.
It subtracts the model record's own published output cap,
and pi's estimator count of the text Advisor puts around the conversation:
the system prompt,
the focused question,
and the user-message headings.
It reserves nothing for a provider's own share of the window.
When serialized context exceeds that effective budget,
Advisor keeps the head and tail and inserts an omission marker.
A budget too small to hold the omission marker yields empty serialized context rather than exceeding the budget.
Set `maxContextChars` only when a project needs a lower hard cap than the selected model allows.

### A refusal for size asks the same model again

A provider can refuse a request for its size even when the request fits the window
that provider publishes.
Advisor then shortens the evidence and asks the same model again,
keeping the system prompt,
the focused question,
and the project instructions whole.
It shortens by the refusal's own numbers where the answer states them,
and otherwise by removing one whole part of the serialized conversation per refusal,
until the request is accepted or no shorter evidence is left.
That last answer ends the call with a capacity refusal,
naming the model and the provider's own text,
and a failure of any other kind is returned unchanged.

Which answers count as a refusal for size comes from the pool package:
`src/run-context.ts` hands the core that package's `isSizeRefusal`,
the one place this account's refusal wordings live,
including the recorded `400 "Context limit exceeded"`
that pi-ai's own overflow list does not read.

FLK:
One provider "Context limit exceeded" isn't a stable limit:
measure repeated same-input outcomes before lowering global context budgets;
prefer model-aware budgeting.

## Verification

Package checks:

```bash
# package/advisor/pi-plugin/README.md
pants --no-pantsd export-codegen //package/advisor/pi-plugin:build
pants --no-pantsd export-codegen //package/advisor/pi-plugin:test.unit
pants --no-pantsd export-codegen //package/advisor/pi-plugin:lint.types
pants --no-pantsd export-codegen //package/advisor/pi-plugin:lint.oxlint
pants --no-pantsd export-codegen //package/advisor/pi-plugin:verify.extension
pants --no-pantsd export-codegen //package/advisor/pi-plugin:verify.host
```

`verify:extension` imports the built artifact and calls its factory against
[the shared fake Pi host](../../pi-shared/extension-verification/README.md),
which is typed whole against the installed `@earendil-works/pi-coding-agent`,
and then reads the Advisor tool's parameter schema out of that host's recording
to assert the focused `question` parameter the tool must expose.
The host's answer and every failure name the extension as the `Advisor extension`,
and a missing registration or a schema without `question` fails the task.

`verify:host` loads the built extension in disposable Pi homes with only faux providers.
It verifies actual tool results,
top-level usage,
metadata-only progress,
straggler cancellation,
successful and failed slash-command records,
an exhausted-credit provider blocked before its sibling model dispatches,
a refusal for size answered with shorter evidence,
and an empty answer asked again one reasoning level lower.
A slow provider keeps its row readable while it waits,
and the recovery a row names is read back out of the host's own partial updates
rather than out of the extension's own word for it.
It supplies no ambient credentials or live conversation,
bounds captured output,
and rejects child stderr.
The dedicated environment guard is set by the task itself.
