# @monochromatic-dev/advisor-core

Host-neutral Advisor core for agent harness adapters:
the scoped secondary-review pipeline behind narrow host ports.

The package holds configuration merging,
effective-scope resolution,
model-budgeted serialized context,
bounded completion recovery,
operation accounting,
and plain-text summaries.
Harness adapters keep registration,
slash commands,
rich TUI rendering,
and session plumbing.
The core reads host facts only through the three ports in `src/ports.ts`:
model resolution,
transcript,
and theme.

## Pi dependency trust

PJA:
Minimize Pi dependencies,
including in Pi and DSH integrations.
Pi's dependency hygiene and code quality have not been cleared for high trust.

## Provenance

The core moved out of `package/advisor/pi-plugin/src` on 2026-10-20 so a DSH variant can
share it without consuming pi build output.
The pi adapter stays at `package/advisor/pi-plugin` and imports this package through the `/ts` subpath
(source-level workspace imports,
`doc/decision/workspace-ts-source-imports.md`).
A future `package/advisor/dsh-plugin` adapter plugs into the same ports.

## The three ports

Model resolution (`AdvisorModelResolution`) supplies registry reads and request auth.
A pi `ModelRegistry` satisfies it structurally,
so adapters pass their registry unchanged.

```typescript
export type AdvisorModelResolution = {
  getAvailable: () => readonly Model<Api>[];
  getAll: () => readonly Model<Api>[];
  getProvider: (provider: string) => Provider | undefined;
  getApiKeyAndHeaders: (model: Model<Api>) => Promise<AdvisorRequestAuth>;
};
```

Transcript (`AdvisorTranscriptSerialization`,
plus `buildContextEntries` on `AdvisorTranscript`) supplies LLM conversion,
serialization,
token estimation,
and the frozen session snapshot.
Host conversion functions satisfy it directly because the parameters mirror the host's mutable message arrays.

```typescript
export type AdvisorTranscriptSerialization = {
  convertToLlm: (messages: AdvisorAgentMessage[]) => Message[];
  serializeConversation: (messages: Message[]) => string;
  estimateInputTokens: (options: {
    readonly systemPrompt: string;
    readonly contextText: string;
  }) => number;
};

export type AdvisorTranscript = AdvisorTranscriptSerialization & {
  buildContextEntries: () => readonly ForeignBorrowed<AdvisorSessionEntry>[];
};
```

Theme (`AdvisorTheme`) supplies semantic foreground tokens for plain-text renderers.
`AdvisorThemeColor` is a closed union (a subset of pi `ThemeColor`),
so host themes satisfy the port under strict variance.
A headless adapter may implement `fg` and `bold`
as identity functions.

```typescript
export type AdvisorThemeColor =
  | 'accent'
  | 'dim'
  | 'error'
  | 'success'
  | 'toolOutput'
  | 'toolTitle'
  | 'warning';

export type AdvisorTheme = {
  fg: (color: AdvisorThemeColor, text: string) => string;
  bold: (text: string) => string;
};
```

## Adapter guide

1. Expose host facts as an `AdvisorRunContext`:
   `modelRegistry`,
   `transcript`,
   `cwd`,
   plus optional `model`,
   `getScopedModels`,
   and `scopedModels`.
2. Call `runAdvisor({ ctx, config, ... })` from `src/run-advisor.ts` with that context.
3. Render results with `renderAdvisorSummary` and `renderAdvisorOperationSummary`,
   or build host components on top of their plain-text output.
4. Keep tool schemas,
   registration,
   and slash commands in the adapter;
   translate onto `AdvisorToolParams`,
   `AdvisorDetails`,
   and `AdvisorRunResult`.

The pi adapter shows the full wiring in `package/advisor/pi-plugin/src/run-context.ts`
(`toAdvisorRunContext`) and `package/advisor/pi-plugin/src/tool.ts` (`runAdvisor` wrapper over `PiAdvisorRunOptions`).

## Moved modules

Core sources moved from `package/advisor/pi-plugin/src` (35 files):
`active-tool`,
`advisor-client`,
`advisor-completion`,
`advisor-completion-client`,
`advisor-completion-error`,
`advisor-deadline`,
`advisor-request`,
`advisor-requested-model`,
`advisor-selection`,
`config`,
`config-schemas`,
`constants`,
`context`,
`context-user`,
`dispatch-scope`,
`operation`,
`operation-attempt`,
`operation-candidates`,
`operation-clock`,
`operation-error`,
`operation-ledger`,
`operation-progress`,
`operation-types`,
`operation-usage`,
`operation-test-fixture`,
`output-eligibility` (removed from the tree on 2026-10-29 in `91edd0b719`;
output budget is now clamped instead of gating scope),
`project-context`,
`provider-credit`,
`rendering-operation`,
`rendering-summary`,
`run-advisor`,
`run-preparation`,
`tool-context-selection`,
`tool-params`,
`types` (each `*.ts` in `src/`).

Unit tests moved alongside them (18 files):
`advisor-client-failure`,
`advisor-client`,
`advisor-request`,
`config-hedging`,
`config`,
`context`,
`core`,
`operation-clock`,
`operation-collection`,
`operation-ledger`,
`operation-recovery`,
`project-context`,
`provider-credit`,
`rendering-operation`,
`rendering-summary`,
`run-advisor-context`,
`run-advisor-operation`,
`selection.characterization` (each `*.unit.test.ts` in `src/`).
`rendering-operation.unit.test.ts` split:
shared keeps the `renderAdvisorOperationSummary` cases,
the pi package keeps the `renderAdvisorResult` delegation case.

Several modules were written here rather than moved,
with their unit tests.
`evidence-size-retry` asks the same model again after a size refusal,
`provider-transient-retry` bounds the one retry a provider adapter may make,
and `advisor-reasoning-level` names the level an empty answer falls to.
The size-reading and evidence-shrinking modules moved on 2026-12-20 into
`package/advisor/evidence-size` as `@monochromatic-dev/advisor-evidence-size`,
and the reviewer system prompt moved into
`package/advisor/reviewer-prompt` as `@monochromatic-dev/advisor-reviewer-prompt`;
the core imports them back from those packages.

## Review reserve and token estimate

The core reads its output reserve from the selected model record's own published cap,
and it reads its character budget from the estimator its host adapter supplies.
Both figures fall under rule `OLR`,
and the answer that placed them there is
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Whether our own reserves count as typed limits".

- Output reserve:
  `model.maxTokens` in the record the host adapter puts in the scope,
  which is `AdvisorReadonlyModel`.
  `maxContextCharsForAdvisorModel` subtracts it from `model.contextWindow`.
- Token estimate:
  the character budget comes from the adapter's own estimator,
  which is `AdvisorTranscriptSerialization.estimateInputTokens`,
  read through `maximumTextCharactersForTokens`.
  That helper asks the estimator how many characters fit the token room,
  so the core holds no characters-per-token figure.
- Framing:
  the core counts the text it puts around the conversation with the same estimator,
  by asking it about the request whose evidence is empty:
  the system prompt,
  the focused question,
  and the user-message headings.
  No figure is typed for the framing,
  and nothing is reserved for the provider's own share of the window.

So a candidate's evidence room is its `contextWindow`,
less its `maxTokens`,
less the estimator's count of that framing,
and a host that hands in no estimate is refused in words,
naming the model and the sealed seam,
rather than sized by a typed figure in its place.

The request's output limit does not move with the reserve.
It stays `config.maxAdvisorOutputTokens`,
clamped to the model record's own cap at dispatch,
as `requestMaxTokens` in `src/advisor-client.ts` does.

A candidate record that publishes no positive finite cap raises `AdvisorOutputCapacityError`,
and so does one whose cap leaves no room beside the counted framing.
A default call passes such a candidate over,
and names it in the selection reason.
An explicit request for it is refused before dispatch.

## One transient retry, and an empty answer asked one level down

Two recoveries are decided per request rather than per model,
and both are recorded on the ledger entry of every request they send.

- A transient failure of one request is retried by the provider adapter itself,
  once.
  `src/provider-transient-retry.ts` asks for exactly that one retry,
  and caps the delay a server may state,
  at the time the shared deadline has left when the request is built,
  so a longer stated delay is refused at once,
  rather than slept through.
  Pi's own classifier decides which failures that retry covers:
  a transport failure carrying no status,
  HTTP 408,
  HTTP 409,
  HTTP 429,
  and every HTTP 5xx.
  An answer of 400,
  401,
  402,
  403,
  404 or 413 is returned at once,
  because pi's list does not retry such an answer
  (`isRetryableProviderError` in `@earendil-works/pi-ai` `dist/utils/provider-retry.js`).
  Nothing is retried for an authentication,
  quota,
  billing,
  abort,
  or tool-use outcome:
  those never reach the provider adapter's retry,
  and the operation classifies them as terminal before any second request exists.
- A successful answer with no visible text is asked again,
  at one reasoning level below the first request.
  `src/advisor-reasoning-level.ts` reads the levels pi says a model supports,
  and names two of them:
  the highest below `max`,
  and the step below it.
  The second request carries the same evidence,
  the same model,
  and the same deadline,
  so the level is the only thing that differs.
  A model that advertises no lower level is not asked again at all:
  the identical request would be a repeat,
  so its empty answer ends that endpoint,
  and the operation moves to its next candidate.

Both recoveries are bounded by the number of requests rather than by a timer,
and neither resets the operation deadline:
the request built after either of them reads what is left of the same deadline.

## A refusal for size shortens the evidence and asks again

A provider's own accounting can be stricter than its published window,
and the core reserves nothing for that difference.
So a terminal answer that refuses the request for its size is answered by
shortening the evidence and asking the same model again,
in `src/evidence-size-retry.ts`.

Shortening at the first refusal is the project's decision,
taken by the owner in the answer recorded at 2026-12-01T06:15:07-05:00,
which chose the option labelled `2: shorten at the first refusal`,
against the reader's ranking and the session's,
and recorded in `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Four answers of the morning of 2026-12-01",
"What the Pi advisor does first when a provider refuses a review for its size".
An unchanged re-ask before shortening is what that answer did not choose,
and the fourth criterion of issue 412 and the third of issue 410 are amended to this order.
How often an identical second request would be accepted stays unmeasured,
and this path sends none;
`src/operation-ledger.ts` keeps one request record per provider call,
with the recovery that sent it,
so a ledger written under this order counts each shortened re-ask and its outcome.

- What may be shortened is the evidence alone:
  never the system prompt,
  the focused question,
  or the project instructions.
  What was dropped is said to the model with `CONTEXT_TRUNCATION_MARKER`
  from `package/advisor/evidence-size`,
  the marker a cut transcript already carries.
- By the refusal's own numbers where it states them.
  `@monochromatic-dev/advisor-evidence-size` reads a limit,
  a size the provider counted,
  or a distance over the limit,
  from the shapes providers document for themselves.
  A stated limit is scaled onto the host estimator's own count,
  when the answer also states the size it counted,
  so a provider that counts tokens differently still guides the cut.
- By one whole part of the serialized conversation where it states none.
  `@monochromatic-dev/advisor-evidence-size` removes the largest middle part the cut may drop,
  and falls back to the head and the tail once no middle part is left.
  Parts are the serializer's own:
  a serialized conversation is its messages joined by a blank line.
  Each refusal removes one part,
  so the path ends in the evidence,
  rather than in a typed count of retries.
- It ends when the request is accepted,
  when the answer is a failure of any other kind (which is returned unchanged),
  or when no shorter evidence can be sent.
  The last raises `AdvisorOutputCapacityError`,
  naming the model and the provider's own answer,
  so the operation reports the refusal instead of retrying it.

Which answers count as a refusal for size is the host's to say,
through `AdvisorRunContext.readsSizeRefusal`.
A host that supplies no reading keeps pi-ai's overflow detector,
which is the list pi itself recovers from.
The pi adapter supplies the reading the pool package owns,
because this account's routes answer with one wording pi's detector does not read;
`package/advisor/pi-plugin/README.md` says how,
under "A refusal for size asks the same model again".

The evidence room each candidate on this account had before this change,
and has after it,
stands in [the planning page's evidence][advisor-budget-evidence].

### Harnesses sharing this core

- `package/advisor/pi-plugin` binds the transcript port to pi's own estimator,
  which is `estimateTextTokens` at 3.5 characters per token.
  Its reserve and its character budget both follow the model record and pi.
- `package/advisor/dsh-plugin` keeps the shared estimator,
  which is `estimateAdvisorInputTokens` at four characters per token.
  Its character budget is therefore what it was.
  Its catalog still substitutes the configured output budget for a route that declares no capacity,
  as `src/catalog.ts` does,
  so its own record's `maxTokens` is in charge wherever DSH publishes one.

[advisor-budget-evidence]: ../../../doc/planning/every-typed-limit-someone-else-owns-in-the-pi-packages-and-how-each-would-be-read-from-its-owner-evidence/evidence-room-before-and-after-2026-11-30.md

## Attempt and request accounting

An operation publishes two records for every provider call it makes.
One is the attempt,
and one is the request.
What separates them is the recovery policy,
not the ledger:

- An attempt,
  one `AdvisorAttemptRecord`,
  is one scheduling unit:
  a model chosen for a slot,
  the preparation before its first request,
  and the recovery decisions taken about it.
  The scheduler decides what happens next from attempt state alone.
- A request,
  one `AdvisorRequestRecord`,
  is one actual provider dispatch.
  It carries the endpoint,
  the attempt number it belongs to and its own ordinal there,
  the evidence sizes that request carried,
  its dispatch and end times,
  its terminal state,
  the provider's stop reason or the thrown failure's text,
  and the usage it reported.

An attempt holds the requests it sent,
and `AdvisorOperationSnapshot.requests` publishes all of them across attempts in dispatch order,
so one durable entry exists for every provider call.
Two recovery paths re-ask a model,
and they group their requests differently on purpose:

- A successful answer with no visible text starts a fresh attempt,
  so the re-ask is attempt 2 of that endpoint.
  It happens only when the endpoint advertises a level below the one it was asked at.
  An endpoint that advertises none ends there,
  instead of being asked the identical question twice.
- A refusal for size asks the same model again inside the same attempt,
  because the evidence,
  not the policy,
  is what changed.
  Both requests stay in that attempt's history,
  and the re-request asks at the level the attempt chose.

Every attempt and every request carries an `AdvisorRequestRecovery`:
`initial` for an endpoint's first request,
`no-text-lower-reasoning` for the attempt an empty answer starts,
and `size-refusal` for the request that replaced a refused one.
So the reason a request exists is recorded,
rather than inferred from an absent field,
and `src/operation-progress.ts` prints it beside the reasoning level name,
never the reasoning text.

Accounting follows the requests rather than the attempts:
one request's latest available usage is counted once,
an attempt's usage is the sum of its own requests,
and the operation's aggregate is the sum of its attempts.
Reasoning tokens and one-hour cache writes are subsets of counters already summed,
so they are reported beside the totals and never added to them.
A request that has not settled when the operation seals is finalized as cancelled with the usage observed so far,
and the snapshot says its accounting may be incomplete.

`src/operation-types.ts` owns these records and their states,
`src/operation-ledger.ts` owns their publication,
`src/operation-attempt.ts` files each request at its own boundary,
and `src/advisor-client.ts` reports a request's settlement before anything decides whether to send another one.

## Why an attempt started

An attempt carries two decisions,
and they answer different questions.

`recovery`,
one of `initial`,
`no-text-lower-reasoning`,
or `size-refusal`,
says why the request that attempt sent was sent.
It is required on every record,
so a reader never infers a recovery from an absent field.

`startReason`,
one of `initial`,
`no-text-retry`,
`fallback`,
or `hedge`,
says why the scheduler started the attempt at all,
and it carries the one thing a recovery reason cannot.
A fallback to another model and an overlapping reviewer each send their own endpoint's first request,
so a recovery note calls both `initial`;
the scheduling decision tells them apart,
because a second model started after the first settled unusable is a fallback,
and one started beside a still-running attempt is an overlap.
The field is optional in the published record and in the validator both renderers use,
so a session persisted before the ledger recorded the decision still renders,
and a decision a later version adds reads as no label rather than as a guess.
`src/operation-progress.ts` and `src/rendering-operation.ts` read its wording from one table.
The row prints the recovery note first and the scheduling decision only where
the recovery note does not already say it,
so a no-text retry is named once.
Which failures are recoverable,
and what a recovery is called,
stays the recovery policy's decision;
`startReason` only says which scheduling decision started an attempt.

## Config policy

Pi’s `--agent-dir` or `PI_CODING_AGENT_DIR` selects the global folder in place of `~/.pi/agent`.
Project settings stay in the project.

`defaultReviewerModel` stays user config only,
settable in the global config file at `~/.pi/agent/extensions/pi-advisor.json` and overridable per project in
`.pi/extensions/pi-advisor.json`.
It never becomes a schema default:
shipped defaults must not pick a reviewer model on the user's behalf,
and the field is optional with no default in `AdvisorConfigFileSchema` (`src/config-schemas.ts`) and `AdvisorConfig`
(`src/types.ts`).
The value is either one key string or an ordered array of key strings;
any other shape fails schema validation.
An empty or blank string clears the key even when another scope sets one.
A project value replaces the global value whole,
whether either side is a string or an array.
An empty array is not a clear:
it refuses default calls,
because an array permits asking only its entries and it names none.

With a string,
selection stays as it was:
the key picks the initial reviewer when it resolves inside the output-eligible scope,
and an absent,
blank,
unresolvable,
or capacity-ineligible key falls through to the default ranking.
With an array,
the initial reviewer and every serial fallback and overlap come only from its entries,
in array order,
each resolved by the same accepted explicit forms.
An entry that is blank,
does not resolve,
resolves to an already accepted entry,
or is not capacity-eligible is skipped and named with its reason in the selection reason.
The array order replaces both current-main avoidance and default ranking:
current main models stay in the array order,
and the ranking policy is not consulted.
When no entry can answer,
the call fails with a message naming each entry and why it was passed over.
An explicit `model` tool argument or `/advisor <slug>` still wins over the array,
exactly as it wins over a string.

## Model selection order

`selectAdvisorModel` (`src/advisor-selection.ts`) and `selectAdvisorRunContext`
(`src/tool-context-selection.ts`) pick the initial reviewer in this order:

1. Explicit `model` tool argument or `/advisor <slug>`:
   exact request,
   no cross-model fallback,
   no overlap.
2. `defaultReviewerModel`.
   With a string,
   it resolves inside the output-eligible scope under the accepted explicit forms (canonical `provider/modelId`,
   unique bare `model.id`,
   unique `model.name`),
   selects the initial reviewer of a default call,
   and leads the fallback candidate order;
   the configured pick is exact only in position,
   so serial fallback and overlap recovery still cover it.
   It wins even when it is the current main model that default ranking would avoid.
   An absent,
   blank,
   unresolvable,
   or capacity-ineligible string key falls through to the default ranking without error,
   and the selection reason records the fall-through.
   With an array,
   every usable entry resolves in array order and becomes the only candidate list,
   so the first usable entry is the initial reviewer and later entries are the only fallbacks or overlaps.
   Skipped entries are named with their reasons in the selection reason,
   and no candidate outside the array is ever asked.
   When no entry can answer,
   including an empty array,
   selection fails with a message naming each entry and why it was passed over.
3. Variant fallback ranking,
   only when `defaultReviewerModel` is absent or a string:
   expected call cost (pi behavior,
   unchanged and bit-identical when the key is unset),
   or the external ranking policy a harness adapter supplies.

`resolveConfiguredDefaultReviewer` reports the scalar lookup as a
`ConfiguredReviewerResolution` (`keyText` with optional `entry`),
so callers can print resolution state without treating a miss as an error.
`resolveConfiguredReviewerArray` (`src/configured-reviewer-array.ts`)
reports every array entry with its resolved model or skip reason and the usable candidate list.

## Ranking seam

Default (non-explicit) ranking goes through `rankDefaultAdvisorCandidates` (`src/default-ranking.ts`).
Callers may pass a `RankAdvisorDefaultCandidates`
policy (`src/types.ts`) via `AdvisorRunOptions.rankDefaultCandidates`;
it receives the eligible candidates with their input-token estimates and the requested output budget,
and returns pre-ranked candidates plus a human-readable ranking reason.
The policy is a comparator or pre-ordering computed inside the harness adapter,
so no harness types enter the core.
The core verifies the policy returned a permutation of its inputs and throws otherwise.

Without a policy,
the built-in expected-cost ranking runs unchanged,
keeping full cost scores in `AdvisorDefaultSelection.ranking` and the details `costRanking`.
With a policy,
ranking entries carry canonical slugs and the policy's reason replaces the cost reason,
so serial fallback and `defaultReviewerModel` composition keep working on either ranking.
Neither ranking runs when `defaultReviewerModel` is an array:
the array fixes the candidate order and the ranking policy is not consulted.

## Behavior picks (Q5 and Q6)

Extraction follow-ups resolve copy disagreements by the grilling picks recorded in
`doc/handover/pi-advisor-dsh-variant-grilling.md`:

- Q5,
  default to richer:
  when merged copies disagree,
  adopt the richer behavior without an approval round and report before/after per pick in the end-of-series report.
  Applied:
  the local `formatDuration` copy in `src/rendering-summary.ts` now follows
  `@monochromatic-dev/numeric-format-core` precision rules (`DECIMAL_BELOW_MS`):
  one decimal below 10ms (`0.3ms`),
  whole milliseconds to 999ms (`51ms`),
  one decimal in seconds (`1.2s`).
  Before,
  it printed the raw number plus unit (`0.34ms`,
  `51.23ms`).
- Q6,
  incumbent wins on ambiguity:
  when the richer variant is ambiguous,
  keep the incumbent (the repo's existing shared implementation when one exists,
  otherwise the information-preserving variant) and report the discrepancy.
  Reviewed and not applied:
  the local `truncateContext` (`package/advisor/evidence-size/src/context-truncation.ts`,
  moved from `src/context.ts` on 2026-12-20),
  `buildAdvisorUserMessageText` (src/advisor-request.ts),
  and config `readJsonFile`
  (src/config.ts) copies keep their incumbent behavior.

## Lint suppressions record

`src/ports.ts` carries four `no-restricted-syntax/no-nullish-union` suppressions,
each a documented declaration suppressed with the `LN6` block form.
Config cannot express them:
the rule forbids the nullish union shape outright,
and every suppressed member must mirror a pi-coding-agent host type exactly so adapters assign host values
without casts.
The mirrors and their sources:

- `getProvider: (provider: string) => Provider | undefined`,
  mirroring `ModelRegistry.getProvider` (`dist/core/model-registry.d.ts`).
- `readonly fromId: string | null` on `AdvisorBranchSummarySessionEntry`,
  mirroring `BranchSummaryMessage.fromId` (`dist/core/messages.d.ts`).
- `readonly fromId: string | null` on `AdvisorBranchSummaryAgentMessage`,
  same mirror.
- `exitCode: number | undefined` on `AdvisorOpaqueAgentMessage`,
  mirroring `BashExecutionMessage.exitCode` (`dist/core/messages.d.ts`).
