# Every typed limit the Pi packages stand on, who owns each, and how a read would arrive

Unapproved and not final.
Written 2026-11-30T00:12:41-05:00 by a Pi run from the branch's own reading of the worktree.
The owner has not declared it complete,
and nothing here is a decision:
no code and no configuration is changed by it.
Open:
the owner's answers to the questions at the end,
the reading of each provider's listing that a fix would rely on,
and whether the two members this repository does not register keep their windows where they are.

What it holds,
in the order a reader needs it:

- what the project has already settled,
  and is therefore not asked;
- how the list was searched,
  and what the search cannot see;
- the list itself:
  limits in shipping code,
  in recorded copies of a provider's listing,
  and separately in tests,
  fixtures and stand-ins;
- where each of the virtual writer's four members gets its window today,
  traced to the line that types it;
- for each number,
  its owner,
  whether that owner publishes it,
  and what the published number counts where the owner says;
- what a number that is read and never checked cannot tell you;
- what would replace each literal,
  each design followed until its disqualifying problem shows;
- what each of those costs a run;
- the questions for the owner,
  with a ranking;
- what this page did not determine.

The record under all of this is
`doc/troubleshooting/pi-virtual-writer-run-ends-on-a-members-context-limit-exceeded-refusal-that-is-neither-handed-on-nor-retried.md`
(read whole at the start of this round),
and the owner's words of 2026-11-29 at about 22:12 and 22:17 in
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "Context limits are never typed as a number",
which became rule `OLR` in `AGENTS.md`.

## What is already settled, and is not asked

- No fix types a window,
  a margin or a reserve.
  The owner:
  "Nothing should manually set context limits to a number.
  I consider that a code smell."
- The project's reading of that,
  in the same record:
  "no fix types a window,
  a margin or a reserve;
  a member's bound is what its owner publishes at run time,
  or what its own refusal shows;"
- And:
  "a refusal for size is handed to the next member,
  so the run never sees it while any member can hold the request."
- Rule `OLR` reaches past context windows:
  "A limit someone else owns (a model's context window,
  a provider's quota,
  a tool's maximum) is read from its owner at build or run time
  or learned from its refusal;
  never typed as a number."
  The decision record says what that widening brings in:
  the driver's table of how many runs each provider takes at once becomes a finding too.
- A read may happen when the code is built,
  not only when it runs.
  The owner's note:
  "build time is fine too.
  Example:
  Rust macros."
- A count a test needs is derived from the named constant,
  the input,
  or the relation under test (rule `MGN`),
  never written as a bare number.

What is open is only how each of those is done,
and what each way costs.

## How the list was searched, and what the search cannot see

Four passes over the three package trees this round names
(`package/pi-plugin`,
`package/pi-shared`,
`package/agent-harness-shared`):

1. A broad `rg` for every identifier that carries a token limit
   (`contextWindow`,
   `maxTokens`,
   `max_context_length`,
   `max_output_tokens`,
   `max_model_len`,
   `context_length`,
   `max_output_length`),
   over `.ts`,
   `.tsx` and `.json`,
   skipping `node_modules` and `dist`:
   626 matching lines in 104 files.
2. A counted inventory by a script this round wrote and ran,
   kept as `keep/inventory-of-typed-limits.mjs` and `keep/inventory-of-typed-limits.txt` in the run's scratch folder.
   It counts a match only where a limit field or constant is assigned a numeric literal,
   which is what a typed limit is,
   and it sorts each file into shipping code,
   test,
   fixture,
   stand-in,
   or verification driver by its path and name.
   The numbers in the sections below are that script's,
   and the command is named in "The counts,
   measured".
3. A reading of each algorithm that makes a decision from a window or an output cap,
   so the list holds the arithmetic and not only the declarations:
   the router's admission and head-member window,
   the goal reviewer's prompt budget,
   the advisor's context budget,
   and the verification models.
4. A separate reading of the two places outside the repository that type a window for these packages:
   Pi's own `~/.pi/agent/models.json`,
   read by a script that printed only provider names,
   how many model rows each holds,
   and which fields its model overrides name;
   and the installed Pi packages under `~/.pi/agent/npm/node_modules`.

What the search cannot see,
and what a reader should therefore not read as an absence:

- Numbers computed from another number rather than written:
  a window halved,
  an output cap taken as a fraction of a window,
  a bound built by arithmetic inside a function.
  The two budget builders in this list were found by reading those functions,
  not by the pattern.
- A limit carried in a `.js` file,
  a compiled artifact,
  or a JSON file whose key is none of the seven names above.
  `dist/` was skipped on purpose:
  it is built from the sources counted here.
- Numbers in prose.
  The planning and decision records quote the owner's own numbers,
  and this page quotes them too;
  a quotation is not a typed limit,
  and the section "Is a recorded copy of a listing a typed number" says why.
- Anything inside a provider.
  The numbers a provider serves today are read at the endpoint and cited with a date,
  and each can change the hour after it was read.
- The account's Pi configuration was read for provider count and override field names,
  not for values.
  A reader who wants the numbers there reads them where they live.
- The verification drivers under `package/pi-plugin/*/src/verify-*` are split off,
  because a stand-in's window is the test's own input.
  They are listed,
  but they are not counted as shipping limits,
  except where they are compiled into a Pi session that a person or a run then uses.

## The list: shipping code that carries a limit someone else owns

108 limit literals in 14 shipping files.
Of those,
106 are nonzero;
the two zeros are the router's "no limits" sentinel and are a shape,
not a bound.

### The Qwen Token Plan facts table

`package/agent-harness-shared/qwen-token-plan-individual-listing/src/model-facts.data.ts`:
thirteen chat rows,
each with `contextWindow: 1_000_000`
(lines 49,
67,
85,
97,
110,
123,
139,
156,
172,
188,
209,
227,
252),
and thirteen `maxTokens` values beside them:
`131_072` on five rows,
`65_536` on two,
`384_000` on five,
`393_216` on `qwen4-max-preview`.

The file's own header says where each group came from:
the builtin rows from pi-ai 1.5.2's bundled `dist/providers/data/qwen-token-plan-individual.json`,
extracted 2026-11-11 and pinned in `src/test-fixtures/fixture.pi-ai-qwen-token-plan-individual-catalog.ts`;
the one documented row (`qwen4-max-preview`) from `doc/audit/qwen-token-plan-individual-model-facts-2026-11-11.md`,
question 2.

So the owner is Alibaba Cloud's Qwen Token Plan,
and the number in our file was copied from Pi's catalog,
not read from the provider's endpoint by us.

The provider's own listing is read by this package,
but for membership only:
`src/snapshot.ts` says "Facts come from `qwenTokenPlanIndividualFacts`,
so this snapshot pins membership only",
and `src/listing.ts` types a listing entry as `{ readonly id: string; readonly created?: number }`.
The run-time refresh in `package/pi-plugin/qwen-token-plan-individual/src/provider.ts`
(`refreshModels`,
around line 334) calls the same fetch,
so a window cannot arrive from that read as the code stands.

### The Neuralwatt recording

`package/agent-harness-shared/neuralwatt-listing/src/snapshot-chunk-1.ts` to `snapshot-chunk-7.ts`:
27 entries,
each carrying `max_model_len` (27 literals) and `metadata.limits.max_context_length` (27 literals),
15 of them also carrying `max_output_tokens`,
and the other 12 carrying no output cap at all.
69 literals in all,
and each entry carries the same window twice,
once as `max_model_len` and once as `max_context_length`,
which the provider's documentation says matches.

`src/snapshot.ts` names the source and the date:
"fetched from GET `https://api.neuralwatt.com/v1/models` on 2026-10-22",
with pricing merged on 2026-11-07T22:41:21-05:00.
A `refresh-snapshot` task regenerates it (`mise.toml`,
line 37) and its last line asks a person to update the fetch date by hand,
so the recording is produced by a read but its date is maintained by hand.

`package/pi-plugin/neuralwatt/src/provider.ts` serves this snapshot as the baseline catalog
and replaces it from the live listing in `refreshModels`,
which means the snapshot's numbers serve on every start until that refresh answers,
and always when the host forbids network access
(`if (!context.allowNetwork)` returns before the fetch).

### The router's provisional window

`package/pi-plugin/rate-limit-fallback/src/model-pools.ts` lines 128 to 131:

```ts
const PROVISIONAL_LIMITS: PoolLimits = {
  contextWindow: 128_000,
  maxTokens: 16_384,
};
```

Its comment says:
"These values are Pi's own fallback for a model that declares no window" (`@earendil-works/pi-coding-agent` 1.7.0,
`dist/core/provider-composer.js`,
`modelFromJson`,
which I read at lines 110 and 111:
`contextWindow: definition.contextWindow ?? 128000` and `maxTokens: definition.maxTokens ?? 16384`).

It is used in one place only,
`headMemberLimits` returning it when no member reports a usable pair (line 206).
After `session_start` the pool re-registers with the registry reader
(`src/index.ts`,
the `bindRegistry` handler around line 330),
so this value stands for the window between Pi's loading of the extension
and the first session's start.
Whether anything reads a provider's catalog in that window is a fact this page does not settle
(see "What this page did not determine").

### Pi's schema defaults, copied into two packages

`package/pi-plugin/neuralwatt/src/constants.ts` lines 22 and 28:
`PI_SCHEMA_DEFAULT_CONTEXT_WINDOW = 128_000` and `PI_SCHEMA_DEFAULT_MAX_TOKENS = 16_384`,
whose docstring says
"pi's `models-configuration` documentation states these defaults for `contextWindow` and `maxTokens`,",
cited to `https://pi.dev/docs/latest/models-configuration`
and used in `src/projection.ts` lines 155 and 156 for any listing entry that discloses no limit.

`package/agent-harness-shared/qwen-token-plan-individual-listing/src/model-facts.ts` lines 126 and 134:
`QWEN_TOKEN_PLAN_DEFAULT_CONTEXT_WINDOW = 128_000` and `QWEN_TOKEN_PLAN_DEFAULT_MAX_TOKENS = 16_384`,
the same two numbers,
used in `src/listing.ts` lines 232,
233,
286 and 294 for a row that states neither
and for the sibling walk when no sibling states one.

The planning record that decided their precedence puts them last in the chain:
"then pi's schema defaults (128000 context,
16384 max output)."

These four are copies of a number Pi publishes.
The owner is Pi,
the number is published (read 2026-11-29 at the documentation page above),
and the copy is exact.
They are in the list because they are literals in our tree,
not because they are wrong.

### The driver's pool table

`package/pi-shared/subagent-driver/src/pool-limits.ts`.
Six rows,
each a count of runs a provider account answers at once,
plus `wallFactor`,
how much longer a run there may last.
Which rows rest on the owner's words and which on a measured refusal:

- `qwen-plan-deepseek`,
  5,
  from the owner's words about a sibling model on the same plan,
  as the plugin's comment puts it,
  "taken from {@link QWEN_PLAN_QWEN4_MAX_PREVIEW} on the same plan rather than measured on this model",
  and the record of 2026-11-26
  (`doc/decision/writer-rounds-take-qwen-first-through-the-virtual-writer.md`) says "Qwen's room is 5 runs at once,
  the figure the pool table took from another model on the same plan,
  until a run measures this model's",
  and inside the plan's published recommendation for its largest tier.
  Not measured on this model.
  The owner reopened the pool on 2026-11-18 and put it first.
- `neuralwatt`,
  `CLOSED_POOL_LIMIT` (0),
  closed by the owner's words of 2026-11-11 replacing it with the qwen plan;
  it was 18,
  the owner's number of 2026-11-11T17:0x.
- `neuralwatt-flex`,
  20,
  the owner's words of 2026-11-11T17:0x:
  "Change flex concurrency to 22-2=20 per model",
  and,
  in the same answer,
  "Neuralwatt said to keep 1 to 2 below the limit because \"a slot frees up a moment after your client sees the
  response finish,
  so a request sent straight away can land as the 23rd\"".
  The 22 under it came from a refusal that named it
  ("max 22 in flight at once",
  the Kimi flex 429 of 2026-11-11T21:4xZ),
  so this row is part owner's words and part measured refusal.
  Its `wallFactor` of 2 is the owner's words of 2026-11-10
  ("They're around 100% slower than standard in practice").
- `opencode-go`,
  20,
  the number it had before it was closed,
  carried across the owner's reopen of 2026-11-16.
  No measurement.
  Its `wallFactor` of 2 is a floor taken from the owner's words that its speed may be worse than flex's.
- `neuralwatt-kimi-flex`,
  20,
  the owner's words of 2026-11-11T17:0x setting every flex pool,
  kept as the number the closed pool returns to.
  The 7 an earlier refusal named was an assumption the owner overturned the same night.
- `qwen-token-plan` (`qwen4-max-preview`),
  5,
  measured from refusals:
  the file records eighteen runs ended by "429 ... Allocated quota exceeded ... insufficient_quota"
  between 2026-11-13T13:56:41 and 15:15:53,
  counted per minute against how many runs were going,
  then corrected at 15:45 when three more ended with only two and three runs going.
  Five is where the plan's published recommendation of six to eight agents on its largest tier meets that measurement.

The two lists that repeat each other,
the driver's member pools and the plugin's member order,
are pinned to one record by comment;
a change to one is a change to the other.

### Budgets subtracted from someone else's window

`package/pi-plugin/goal/src/constants.ts`:
`REVIEW_OUTPUT_TOKENS = 16_384` (line 55),
`REVIEW_FRAMING_TOKENS = 256` (line 60),
`ESTIMATED_CHARACTERS_PER_TOKEN = 4` (line 65).
`src/review-contract.ts` lines 460 to 468 subtract the first two from a candidate's
`contextWindow` to decide how much evidence fits,
and turn the difference into characters with the third.

The file's fourteenth literal in the count is a documentation one:
`buildBudgetedGoalReviewPrompt({ evidence, contextWindow: 128000, humanInputAvailable: true })`
in the `@example` at line 439,
which shows an input rather than setting a default.
It is counted because it is a number written in the tree,
and it needs nothing done to it.

The window is the candidate's,
so the owner is whoever serves that model.
The other three are ours:
an output request,
a framing allowance and a ratio.
They are in the list because they are numbers about somebody else's window that decide
whether the request is truncated before it is sent,
and because a reserve is exactly what the owner's sentence rules out typing.

`package/agent-harness-shared/advisor/src/constants.ts`:
`DEFAULT_MAX_ADVISOR_OUTPUT_TOKENS = 32_000` (line 56),
`DEFAULT_CONTEXT_OVERHEAD_TOKENS = 256` (line 51),
used in `src/context.ts` lines 240 to 247 to subtract from `model.contextWindow`.
The 32_000 is a request budget the advisor clamps to the route's own advertised capacity
(`src/advisor-client.ts` lines 253 to 272),
so the route's number wins where there is one.

### Scripted models in verification sessions

Three that are shipped code and run in a real Pi session,
with windows chosen for the script and not for a provider:

- `package/pi-plugin/goal/src/pi-runtime-verifier-provider.ts` lines 486 and 487:
  `contextWindow: 16_384`,
  `maxTokens: 4_096`.
- `package/pi-plugin/guardrail/src/pi-runtime-verifier-scripted-provider.ts` lines 41 and 42:
  the same pair as `SCRIPTED_LIMITS`,
  whose docstring gives it as "Context and output limits of the scripted model,
  enough for three tool calls."
- `package/pi-plugin/model-retirement/src/mise.verify-extension.ts` lines 126 and 127
  (`128_000`,
  `4_096`) and line 190 (`8_000` for a classifier),
  and `src/disposable-host.ts` line 37:
  `OVERRIDDEN_CONTEXT_WINDOW = 750_000`,
  written into a disposable host's `models.json` for two models,
  against a comment that says "against the bundled 272000",
  a number that also appears as text in `src/verify-host.ts` line 165.

These are stand-ins for a model,
so by the rule that a stand-in's numbers are the test's own input they are allowed to be anything.
What is not allowed is that the last two are copies of somebody's real numbers:
272_000 is a window some model really has,
and 750_000 was chosen to differ from it.
The 272_000 is the one that should be derived from whatever the run reads,
not restated in a comment and a check line.

### Percentages of a provider's own quota

`package/agent-harness-shared/usage-projection/src/constants.ts` lines 47,
52,
57,
62 and 69:
`RATE_LIMIT_REMAINING_THRESHOLD = 50`,
`RATE_LIMIT_CRITICAL_THRESHOLD = 10`,
`RATE_LIMIT_CAUTION_THRESHOLD = 25`,
`PROJECTED_OVERRUN_THRESHOLD = 100`,
`MIN_USAGE_PERCENT_FOR_PROJECTION = 5`.
These are cutoffs on a percentage the provider reports,
so they scale with the provider's own number and are not a typed copy of it.
They are listed because they are the closest thing in the tree to "a fraction of a quota typed as a literal",
and because the answer for them is different:
they decide a colour on a status line,
never whether a request is sent.

## The list: tests, fixtures and stand-ins

128 limit literals in 36 test files,
63 in 10 fixture files,
6 in 2 stand-in files,
and 4 in the 2 verification files named above,
298 nonzero numbers in 309 occurrences over 64 files.

Where those are fine,
by rule `MGN` and by the rule that a stand-in's numbers are the test's own input:

- A stand-in whose window exists to make a behaviour reachable:
  `package/pi-plugin/rate-limit-fallback/src/verify-stand-in-members.ts` lines 38 and 39
  (`1_048_560`,
  `65_536`,
  "the size of a modern DeepSeek lane") and lines 47 and 48 (`contextWindow: 100_000`,
  `32_768`,
  "small enough to sit under Pi's built-in members of the same pool,
  so a stale provisional window cannot pass for the registry's value").
  The second pair is derived from the relation under test,
  which is exactly what `MGN` asks.
- A boundary input that holds no provider's number:
  `package/pi-plugin/openai-fast/src/catalog.unit.test.ts`
  (`654_321`,
  `777_777`,
  `543_210`),
  `src/catalog-registration.unit.test.ts`
  (`123_123`,
  `98_765`,
  `321`),
  `src/host-auth-catalog.unit.test.ts` (`444_444`,
  `22_222`),
  `src/provider-catalog.unit.test.ts` (`987_654`).
  A test that the catalog copies a field needs a value the field cannot be confused with,
  and these are that.
- A small window a test needs to reach a clamp:
  `src/priority-stream-simple.unit.test.ts` line 89 (`contextWindow: 512`),
  `package/pi-shared/model-review/src/attempt.unit.test.ts`.

Where a test repeats a number it should derive:

- `package/pi-plugin/rate-limit-fallback/src/member-limits-fixture.ts` lines 31 to 50:
  `1_000_000`,
  `384_000`,
  `524_288`,
  `65_536`,
  `1_000_000`,
  `384_000`,
  `1_048_560`,
  `393_216`.
  These are the four members' real windows,
  copied into a fixture that answers "what limits does each member report".
  Every test that uses it asserts against them,
  so the fixture is a second typed copy of the same provider numbers the sources carry,
  and a provider that changes a window has to be changed in two places.
  A better shape is for the fixture to read the same table the shipped code reads,
  and to state only the relation a test needs.
- `package/pi-plugin/qwen-token-plan-individual/src/builtin-catalog.fixture.json`:
  20 literals (`1000000`,
  `131072`,
  `384000`,
  `65536`).
  Its header calls it a pinned copy of pi-ai 1.5.2's catalog,
  extracted once,
  and a characterization test asserts our table reproduces it byte for byte.
  As a recording of a catalog it is legitimate;
  as a fixture every future change must also satisfy it is a second place a provider number lives.
- `package/agent-harness-shared/model-selection/src/test-fixtures.ts` lines 123 and 124
  use `CONTEXT_WINDOW` and `MAX_TOKENS` constants rather than bare numbers,
  which is the shape the rest should have.
- The verification literals in `model-retirement` that restate 272_000 in a comment and a check line,
  named above.

## Adjacent literals this list leaves out, and why

These are numbers someone else's system sets that this page did not count as owned limits,
with the reason:

- Wall clocks,
  timeouts and holds that bound *our* behaviour toward a provider:
  `COMMAND_ANSWER_MILLISECONDS`,
  `START_UP_ANSWER_MILLISECONDS`,
  `SHUTDOWN_GRACE_MILLISECONDS`,
  `TEARDOWN_ANSWER_MILLISECONDS` in `package/pi-shared/subagent-driver/src/driver-constants.ts`,
  and `UNREACHABLE_MEMBER_HOLD_MS` and `QUOTA_READ_TIMEOUT_MS` in the plugin.
  Each already cites a measurement or an owner decision beside it,
  and none is a number a provider publishes.
- Retry counts copied from Pi:
  `MODEL_ERROR_RETRY_CAP = 3` and the two delays under it.
  Their comment says they are taken from Pi's own `retry` defaults,
  which makes Pi the owner and the copy exact.
  `START_ATTEMPTS = 3` is the same kind.
- The poll interval and the wait behind a quota read:
  `QUOTA_READ_INTERVAL_MS = 1_000` cites Neuralwatt's own words:
  "NeuralWatt's guide says `/v1/rate_limits` is rate-limited to 2 requests per second per customer and
  asks clients to poll at most once per second",
  so it *is* a number read from its owner and written down.
  It belongs to the list by the letter of `OLR`;
  I left it here because a fix follows the same path as the last question's answer,
  and counting it twice would double the question.
- Protocol and format constants:
  a status code,
  a per-minute multiplier,
  a character-per-token ratio used to size our own buffer.
  They are not limits anybody else owns.

## Where each member of the virtual writer gets its window today

The virtual writer is `rate-limit-fallback/writer`,
whose members are,
in order,
`qwen-token-plan-individual/deepseek-v4.1-flash-1017`,
`synthetic/hf:deepseek-ai/DeepSeek-V4.1-Flash-1017`,
`opencode-go/deepseek-v4.1-flash`,
`neuralwatt/deepseek-v4.1-flash-flex`
(`package/pi-plugin/rate-limit-fallback/src/model-pools.ts`,
`BOTH_POOLS_MEMBERS`,
lines 36 to 53).

The path every member's window travels:

1. Each provider package registers its models with Pi.
   A model record is `{ id, contextWindow, maxTokens, ... }`.
2. Pi composes that record from several layers
   (`@earendil-works/pi-coding-agent` 1.7.0,
   `dist/core/provider-composer.js`):
   a bundled catalog row,
   then `models.json` custom rows,
   then the extension's own list,
   then `models.json` `modelOverrides` on top (line 380 to 383 proves the order:
   `applyModelsJson` then `applyExtension` then the override map).
   An extension model's limits come from its own definition and nothing else:
   `extensionModelFromDefinition` (line 133) spreads the definition it was handed.
3. At request time the router asks the registry for the exact member
   (`src/dispatch-request.ts` line 197,
   `memberWindow: physical.contextWindow`) and compares that with the request's estimated input tokens.
4. At registration the pool advertises a window to Pi,
   taken from the head member the registry can resolve
   (`src/model-pools.ts`,
   `headMemberLimits`),
   so Pi compacts on that member's window.

Each member,
to the line that types its window:

### qwen-token-plan-individual/deepseek-v4.1-flash-1017

The window comes from this repository,
not from the provider.
`package/pi-plugin/qwen-token-plan-individual/src/provider.ts`
seeds its catalog from `qwenTokenPlanIndividualListingSnapshot.entries`
(`snapshotModels`,
line 111),
and the mapping resolves each id's facts from `qwenTokenPlanIndividualFacts`,
row `deepseek-v4.1-flash-1017`:
`contextWindow: 1_000_000`,
`maxTokens: 384_000` (`model-facts.data.ts`,
lines 224 to 229).
That is the first typed number on this path.
The run-time refresh reads the listing for ids and `created` stamps only,
so nothing corrects it later.

### synthetic/hf:deepseek-ai/DeepSeek-V4.1-Flash-1017

This member comes from outside the repository,
from an installed Pi package:
`@benvargas/pi-synthetic-provider` version 1.2.8,
listed as `npm:@benvargas/pi-synthetic-provider` in `~/.pi/agent/settings.json`.
Its `extensions/models.ts` maps the provider's own listing:
`contextWindow: model.context_length || 128000` and `maxTokens: model.max_output_length || 32768`
(lines 265 and 266),
and when that fetch fails it serves `getFallbackModels()`,
which for this id holds `contextWindow: 524288`,
`maxTokens: 65536` (lines 441 to 448).
So on a normal start the number is the provider's own,
read at start;
on a failed read it is this package's typed copy of a past reading,
which is where the 524_288 the record names comes from.

### opencode-go/deepseek-v4.1-flash

Pi's own bundled catalog,
not ours and not the provider's live listing.
`@earendil-works/pi-ai` 1.7.0,
`dist/providers/data/opencode-go.json`,
row `chat:deepseek-v4.1-flash`:
`"contextWindow":1000000,"maxTokens":384000`.
`~/.pi/agent/models.json` holds no `opencode-go` entry,
so nothing overrides it.
The provider's own listing publishes the same pair today,
and Pi's bundled copy is as old as the installed Pi.

### neuralwatt/deepseek-v4.1-flash-flex

Our own `package/pi-plugin/neuralwatt`,
seeded from the snapshot row `deepseek-v4.1-flash-flex`:
`max_model_len: 1_048_560`,
`max_context_length: 1_048_560`,
`max_output_tokens: 393_216`
(`snapshot-chunk-5.ts`,
lines 114 to 148),
and replaced at run time by `GET https://api.neuralwatt.com/v1/models`
through `refreshModels` when the host allows network.

### What the pool advertises, and what the run actually meets

The head member is the qwen one,
so the pool advertises `contextWindow: 1_000_000` after the first session binds,
and Pi compacts against a million tokens.
The member Pi actually meets may be the second,
whose window is 524_288,
and the record's runs show what happens then:
Pi compacted at 519_384 and 513_994 tokens,
which are over the second member's window and far under the advertised one.

## For each number: its owner, and whether the owner publishes it

One provider at a time.
Every endpoint and the time it was read are in "Evidence".

### Qwen Token Plan individual

- The window and the output cap:
  owner Alibaba Cloud.
  Published,
  per model,
  on the model's documentation page:
  `deepseek-v4.1-flash` and the `-1017` snapshot both read Max Input Length 1000000,
  Max Output Length 393216,
  Context Window 1000000.
- The shape of a listing that carries them:
  Alibaba's "List models" documentation describes `model_info` as "Context length information of the model",
  carrying `context_window` ("Total context window length"),
  `max_input_tokens`,
  `max_output_tokens` and three reasoning-specific fields
  (read through the audit at `doc/audit/qwen-token-plan-individual-model-facts-2026-11-11.md`,
  question 1,
  which cites the page).
  That documentation is for Model Studio's `ListModels`.
  This package's listing endpoint is a different host
  (`token-plan.maas.qwencloudapi.com`,
  from `src/snapshot.ts`),
  so whether that endpoint returns `model_info` is **not verified here**:
  I sent it no request,
  because the endpoint needs a credential.
- Reads a window at run time today:
  no.
  It reads ids and `created` stamps only.
- Concurrency:
  not published per account.
  Published is a recommendation by tier:
  Lite 1-2 Agents,
  Essential 2-3,
  Standard 3-4,
  Pro 6-8,
  with "Rate limits are adjusted dynamically based on overall load" and "Plan rate limits cannot be increased".
  The pool's 5 sits inside the top tier's range;
  which tier this account holds is not something this page determined.

### Synthetic

- The window:
  owner Synthetic.
  Published,
  and readable with no key:
  `GET https://api.synthetic.new/openai/v1/models` returns,
  for `hf:deepseek-ai/DeepSeek-V4.1-Flash-1017` today,
  `context_length: 524288`,
  `max_output_length: 65536`,
  `always_on: true`.
  The documentation page for that endpoint shows the same two field names in its example.
- Reads it at run time today:
  yes,
  through the third-party package above,
  with its own table as the fallback when the read fails.
- Concurrency:
  not published.
  What is published is a subscription quota,
  `GET /v2/quotas`,
  whose documented fields are `subscription.limit`,
  `subscription.requests` and `subscription.renewsAt`.
  It carries no concurrency field,
  and the plugin already reads it after a refusal
  (`src/quota-endpoints.ts`).

### opencode-go

- The window:
  owner OpenCode.
  Published,
  readable with no key:
  `GET https://opencode.ai/inference/go/v1/models` returns,
  for `deepseek-v4.1-flash`,
  `"limit": {"context": 1000000, "output": 384000}`.
  The Console documentation says "`context` is the context window.
  `input` caps a request's input when the model sets one.
  `output` caps the response",
  and this model sets no `input`.
- Reads it at run time today:
  no.
  The value is Pi's bundled catalog row.
- Concurrency:
  not published as a count.
  Published instead:
  the plan's window rules
  (the 5-hour limit is "20% of your monthly allowance",
  the weekly limit "50%",
  the monthly allowance resets with the paid period),
  a usage endpoint,
  `GET /inference/go/v1/usage`,
  whose meters are `rolling`,
  `weekly` and `monthly`,
  each with `status`,
  `percent` and `resetsAt`,
  and each model's monthly allowance in the model's own `go.monthly_usage`.

### Neuralwatt

- The window:
  owner Neuralwatt.
  Published,
  readable with no key:
  `GET https://api.neuralwatt.com/v1/models` returns for `deepseek-v4.1-flash-flex` `max_model_len: 1048560` and
  `metadata.limits: { max_context_length: 1048560, max_output_tokens: 393216, ... }`.
  The same endpoint documents a `scope` field (`public` or `customer`)
  so a caller can tell a credential-less read from an authenticated one.
- Reads it at run time today:
  yes,
  after the snapshot has already answered.
- Concurrency:
  published,
  live,
  per model and lane.
  `GET /v1/rate_limits` returns,
  per model,
  `floor`,
  `flex_floor`,
  `burst_ceiling`,
  `effective_concurrency`,
  `burst_active` and `source`,
  and the guide says "Do not hard-code the burst number."
  It asks a client to "use `/v1/rate_limits` rather than assuming a fixed ceiling"."
  The plugin already reads this after a 429 (`src/quota-endpoints.ts`),
  and it is the only one of the four providers that publishes a live count.
  The account-level table publishes floors and ceilings too
  (Max:
  floor 15,
  burst ceiling 20),
  which is the nearest published number to the 20 in the driver's table.

### Pi

- The `128_000` and `16_384`:
  owner Pi,
  published in its models documentation,
  and written into any model record that declares neither
  (`provider-composer.js` lines 110 and 111).
- Copied exactly in two of our packages,
  as listed above.

### The driver's pool counts

Owners:
the provider accounts,
as the owner described them,
plus the owner's own words.
Published by their owners:
only Neuralwatt publishes a live count.
Qwen publishes a range by tier;
Synthetic and OpenCode publish none.
So four of the six rows rest on the owner's words alone,
one rests on a refusal and the owner's words,
and one rests on a measured set of refusals.

## What a published window counts, where the provider says

This matters more than the size,
because the router compares input alone against the number.

- Alibaba,
  for this model,
  publishes the two capacities separately:
  Max Input Length 1000000 and Max Output Length 393216,
  with Context Window 1000000 equal to the input figure.
  Read plainly,
  the published window is what the input may be,
  and the answer has its own cap beside it.
  The page does not say the output is counted inside the context window.
- Neuralwatt publishes the opposite,
  in so many words:
  `max_context_length` is "Maximum tokens (prompt + completion) the API will accept",
  and `max_output_tokens` is "Maximum tokens the API will return in a single completion.
  A request whose `max_tokens` is larger is lowered to this cap rather than rejected".
  So for this member the answer comes out of the same window the input is counted against.
- OpenCode publishes two fields and a sentence about each,
  and says nothing about whether output counts inside `context`.
- Synthetic publishes `context_length` and `max_output_length` with no statement about the relation.
- Pi's own `contextWindow`,
  as its documentation frames it,
  is what compaction is measured against,
  and Pi fits the answer inside what the window leaves:
  `clampMaxTokensToContext` (`@earendil-works/pi-ai` 1.7.0,
  `dist/api/simple-options.js`,
  lines 13 to 23) computes `room = model.contextWindow - input - margin`
  and returns the output cap from it,
  with `margin = Math.max(4096, ceil(input * 0.15))`.
  So the Pi that hands the request over already treats the window as holding both.

Two of the four members' published windows carry a documented meaning,
and they disagree with each other.
Reading a window therefore does not by itself tell a router what to compare it with.

The plugin's own README already states both halves of this,
and it was written before the runs that ended:

- "A member's window holds the request's input and its answer together,
  and the router compares only the input:"
- "No margin sits between that estimate and a member's window."

The first sentence is true of the Neuralwatt member and of Pi's own arithmetic,
and is not what Alibaba publishes for its model.
The second is a decision about estimates,
and it leaves the semantic gap in the first one untouched.

## The member that refuses below the window it publishes

The record's measurement:
Synthetic's member,
registered with a window of 524_288,
refused requests the router had counted at 513_994 and 519_384 input tokens,
while it had answered a request it reported as 514_915 prompt tokens two minutes before.
`opencode-go` answered a request of 518_872 tokens in the same minute.

What that means for a number that is read and never checked:

- A read window is an upper bound the owner is willing to advertise,
  not a promise that a particular request of that size will be accepted.
  The record's own words for the gap:
  "So what it can take as input is less than the window it publishes,
  most likely because the answer's room counts against the same window;
  that reading is an inference and is not measured."
  The gap here is about 10_000 tokens,
  which is of the order of the answer's room if the window holds input and answer together
  (65_536 published output cap),
  and of the order of Pi's own margin,
  which is 15% of the input,
  though the cap it returns is also bounded by the member's `maxTokens`.
  The record files that as an inference and not a measurement,
  and so does this page.
- A handled refusal is the only evidence that is about *this* member and *this* request.
  A read number cannot stand in for it,
  so a design that only reads still meets the refusal the record describes,
  one request later at best.
- The refusal is also the only place a provider's own semantics show up as behaviour.
  Synthetic publishes no statement about input and answer sharing a window;
  its refusal is consistent with sharing,
  and with a dozen other explanations.
  A read cannot turn that into knowledge.
- Conclusion this page draws,
  and offers:
  reading is necessary but not sufficient.
  Whatever replaces each literal,
  the refusal path has to carry the run,
  which is what the decision already says.
  Reading changes how often the refusal path is used,
  not whether it works.

## What would replace each literal

Five designs,
each followed until its disqualifying problem shows.
They are not exclusive:
the shape the evidence points at is a combination,
which the questions at the end put to the owner.

### Option A: read the window from the provider's listing when the run starts

How it works:
at the moment a member is registered or refreshed,
read that provider's own model listing and take the member's own published window from it.
Neuralwatt and Qwen already have the transport for this,
Synthetic's package already does it,
OpenCode's endpoint needs no key.
Nothing is typed;
the value lives in memory.
Stores nothing for good.

Its disqualifying problem:
the number arrives with no meaning.
Reading gives a window and an output cap,
and nothing in either says whether the answer is counted inside the window
(Neuralwatt says it is,
Alibaba's page reads as if it is not),
so a router that reads and then compares input alone against it commits exactly the mistake the record describes,
with a fresher number.
Second,
for Qwen's plan the listing that our code reads is documented to carry ids and stamps,
and the endpoint that would carry `model_info` is a different host whose response this round did not verify.
Third,
a read at start adds one request per provider to every start,
which is the cost section's subject.

### Option B: read the window from Pi's own catalog

How it works:
the router already does this.
`memberLimitsReader` (`src/index.ts`,
around line 108) reads `registry.find(provider, id)`
and returns `{ contextWindow, maxTokens }`,
and the pool re-registers with it on `session_start`.
Pi's registry recomposes the whole provider list on each `getModels()` call
(`provider-composer.js` line 357 to 381),
so a window that changed inside a member's package arrives at the next read with no code change.
The literal it would replace is `PROVISIONAL_LIMITS`.

Stores nothing for good.
Costs no request:
the catalogs are already loaded.

Its disqualifying problem:
before a session starts there is no registry,
and Pi reads provider catalogs with no session in at least one path
(`--list-models`:
`dist/main.js` line 326 and lines 810 to 813,
 then `dist/cli/list-models.js` prints `context` and `max-out` for each model).
So the pre-bind catalog needs a number from somewhere,
and the only sources are Pi's own default,
a recording,
or nothing.
It also does not remove the typed number from the tree in the two members this repository does not register:
Pi's bundled `opencode-go.json` row and the third-party Synthetic table are somebody else's typed numbers,
and reading them is deferring,
not reading from the owner.

### Option C: learn the bound from the member's refusal

How it works:
a refusal that names size is recognised at the member,
recorded against that member's label as the largest input it would not take,
and the same request is handed to the next member.
A later request is not sent to that member when its estimate is at or above the recorded bound.
Nothing is written at build time;
the record lives as long as the session.

Its disqualifying problem:
the first request of the session pays the refusal,
and the refusal may arrive after Pi has already compacted.
It also depends on recognising the wording,
which is nobody's published contract:
`Context limit exceeded` is what this member says,
and Pi 1.7.0's own list does not hold it (`@earendil-works/pi-ai` 1.7.0,
`dist/utils/overflow.js`).
A provider that changes its wording silently disables the learning.

### Option D: leave the window unknown

How it works:
the pool advertises no window,
and Pi decides compaction from what remains.
Nothing is typed and nothing is read.

Its disqualifying problem:
Pi compacts on a threshold taken from the selected model's window,
so a window of zero makes it compact on any non-empty context
(`src/model-pools.ts` lines 122 to 124 say exactly this),
and a window it treats as absent makes it compact never and then refuse at every member in turn.
So this is not a design;
it is a description of what happens today if the literal is deleted and nothing takes its place.

### Option E: keep a recorded copy of the owner's own words

How it works:
the checked-in snapshot stays and is served before any live read,
regenerated by the `refresh-snapshot` task in each listing package,
which fetches the provider's endpoint and rewrites the data files.

Its disqualifying problem:
a recording is stale by construction.
The Neuralwatt snapshot of 2026-10-22 no longer matches the endpoint:
read today,
it holds 24 entries where the snapshot holds 27;
`deepseek-v4-flash`,
`deepseek-v4-flash-flex`,
`deepseek-v4-flash-speed`,
`kimi-k3`,
`kimi-k3-fast` and `kimi-k3-flex` are gone,
and `kimi-k3.1-pro`,
`kimi-k3.1-pro-flex` and `mammoth-1` have arrived.
Every window the gone ids carried is now a number about nothing.
As a fallback while a live read is unavailable it is defensible;
as the source of a bound a router compares against it is the drift `OLR` exists to prevent.

### Is a recorded copy of a listing a typed number

Yes,
it is a number written into our tree,
and `OLR`'s "read at build time" branch is what can make it acceptable.
Three things separate a recording from a literal:

- **How it got there.**
  The Neuralwatt chunks are produced by a task that fetches the endpoint
  and rewrites them,
  so the number came from its owner.
  The Qwen facts table was extracted by hand from Pi's catalog and does not say when the provider last agreed.
- **What it says about itself.**
  The Neuralwatt snapshot names the endpoint and the fetch date in `src/snapshot.ts`
  and asks a person to update that date after a regeneration,
  so the date is maintained by hand.
  The Qwen snapshot names its fetch time and says facts come from the table,
  not from the fetch.
- **What reads it.**
  A recording that is only a fallback,
  with the live endpoint read first,
  is a cache.
  A recording that is the sole source of a bound the router compares against is a typed number with a citation.

By that reading the Neuralwatt recording is a cache with a citation and the Qwen facts table is a typed number.

### Literals in tests and stand-ins

Where a test's number is fine,
by `MGN`:

- it is the input that makes the behaviour reachable and the assertion names the same constant
  (`test-fixtures.ts` line 123,
  `verify-stand-in-members.ts` line 47);
- it is a boundary value chosen so it cannot be confused with a real one
  (`654_321`,
  `987_654`,
  `444_444`);
- it is derived from the relation under test,
  and the test says so.

Where a test repeats a number it should derive:

- `member-limits-fixture.ts` holds the four real members' windows a second time;
- `builtin-catalog.fixture.json` holds Pi's old catalog a second time;
- `model-retirement`'s 272_000 appears in a comment,
  a constant's docstring and a check line,
  so a change to the bundled window has three places to find.

A fix here does not need new machinery:
the fixture can import the shipped constant,
as `model-selection`'s fixture already does.

## What each option costs a run

### Start time

- A:
  one request per provider whose listing is read,
  plus the time the endpoint takes.
  Neuralwatt's and Qwen's listing reads already happen at mount and are bounded at
  10 seconds each (`NEURALWATT_LISTING_TIMEOUT_MS`,
  `QWEN_TOKEN_PLAN_INDIVIDUAL_LISTING_TIMEOUT_MS`),
  so the cost is the endpoint's latency inside a bound that already exists,
  and the route stands from the snapshot meanwhile.
- B:
  nothing.
- C:
  nothing at start;
  one refused request per member per session when it first happens.
- D:
  nothing.
- E:
  the `refresh-snapshot` task's own run,
  outside the run's start.

### A request to a provider at start

- A:
  yes,
  one per provider.
  Synthetic's and OpenCode's listings need no credential;
  Qwen's does;
  Neuralwatt's does not have to.
- B:
  no.
- C:
  no.
- D:
  no.
- E:
  no,
  if the recording is regenerated by a person or a task rather than by the run.

### With no network

- A:
  the live read fails and the catalog is whatever the package already serves:
  our snapshot for Neuralwatt and Qwen,
  the third-party table for Synthetic,
  Pi's bundled row for OpenCode.
  All four then carry typed numbers again,
  which is the second half of why A alone is not a fix.
- B:
  unchanged;
  the registry composes the same static catalog.
- C:
  unchanged;
  nothing is learned,
  and every member is tried.
- D:
  unchanged.
- E:
  unchanged,
  and this is the case E exists for.

### When the provider's listing is wrong

- A:
  the pool believes it.
  A window published larger than the service accepts produces exactly the record's failure,
  with the router's decision freshly justified;
  a window published smaller passes over members that could hold the request.
- B:
  the pool believes Pi's copy of it,
  which can be older than the listing.
- C:
  the member's own refusal corrects a wrong read for the rest of the session,
  which is the only one of these that gets more right over time.
- D:
  nothing to be wrong,
  nothing to be right.
- E:
  the pool believes the date on the recording.

### What none of them changes

Pi's compaction threshold is still taken from one member's window,
and the record's failure began with that:
Pi compacted against the member that answered,
after the run had already ended.

## Questions for the owner

Five,
fewest first,
each a real choice between ways that differ in what they do.
Each option says how it works,
what it stores for good,
and what it gives up.
The ranking gives the reason for every adjacent pair.

Two candidate questions were cut because the record already answers them:
whether a refusal for size should be handed to the next member (settled:
it is),
and whether a fix may type a window,
a margin or a reserve (settled:
it may not).

### Question 1: does the pool remember a member's size refusal, and for how long

Settled by the record:
the request is handed on.
Open:
whether the refusal becomes a bound.

- **A.
  Remember it for the session (recommended).**
  How:
  the member's label gets the largest input it refused,
  and no later request of that size or larger is sent to it until the session ends;
  the number is forgotten with the session.
  Stores:
  one number per member,
  in the session's memory,
  nowhere on disk.
  Gives up:
  a member that would have accepted the request later in the same session is skipped,
  so capacity is lost for the rest of the session in exchange for not repeating the refusal.
- **B.
  Hand it on and remember nothing.**
  How:
  every request is tried at every member in order,
  refusal or not.
  Stores:
  nothing.
  Gives up:
  every request over the bound pays one wasted refusal,
  which is one round trip and,
  for a member that never recovers within the session,
  a cost on every turn.
- **C.
  Remember it until the next compaction.**
  How:
  the bound is dropped when Pi compacts,
  because a compacted transcript is smaller.
  Stores:
  the bound and a marker of the compaction.
  Gives up:
  the bookkeeping,
  and it learns the bound again after every compaction if the transcript grows back.

Ranking:
A > C > B.
A beats C because the bound is about the member's capacity,
not the transcript's size,
and dropping it after a compaction re-learns a fact the session already paid for.
C beats B because a transcript that was compacted once will very often be that size again,
so C at least is silent where B spends a refused request each time.

### Question 2: what the pool advertises before a session binds

`PROVISIONAL_LIMITS` stands from Pi's loading of the extension to the first `session_start`.

- **A.
  Register no pool model until a session binds (recommended).**
  How:
  `registerProvider` is called from `session_start` only,
  never from the extension's load,
  so the pool enters Pi's catalog with the head member's window and never with a number of ours.
  Stores:
  nothing.
  Gives up:
  the pool is absent from `--list-models` and from any provider list read before a session,
  and whether Pi resolves a command line's `--model rate-limit-fallback/writer` before
  `session_start` is a fact this page did not determine;
  if it does,
  this option removes the pool from every launch.
- **B.
  Advertise a pool model with no window,
  and let the bind supply one.**
  How:
  the pool registers at load as today,
  with `contextWindow` left out.
  Stores:
  nothing.
  Gives up:
  between the load and the bind Pi reads a window of zero for the pool,
  and `src/model-pools.ts` notes that a zero window makes Pi compact on any non-empty context;
  whether a request can be dispatched in that window is not determined here,
  so the cost is a hazard whose reach is unknown rather than a measured one.
- **C.
  Keep one number in the extension,
  cited to Pi's schema default.**
  How:
  as today,
  `PROVISIONAL_LIMITS`.
  Stores:
  the number in the source.
  Gives up:
  a typed window,
  which `OLR` forbids,
  and the number is wrong for every member the pool actually has,
  which is why the tests had to assert it is replaced after the bind
  (`verify-held-model.ts` lines 137 to 147 do exactly that).

Ranking:
A > C > B.
A beats C because it is the only one of the three that leaves no typed window and no zero window in play,
and its cost is a display and launch-path question that one measurement answers.
C beats B because a wrong number that is replaced at the bind is a known cost,
while a zero window in the same interval is a hazard whose reach nobody has measured.

### Question 3: how the pool's run counts (5, 20, 20, 20, 0, 5) are read

`OLR` reaches these,
and only one of the four providers publishes a live count.

- **A.
  Read the count where the provider publishes one,
  keep the owner's numbers as a setting for the rest
  (recommended).**
  How:
  Neuralwatt's `/v1/rate_limits` supplies floor,
  flex floor,
  burst ceiling and the effective cap
  for the model and lane at the moment of admission;
  Qwen,
  OpenCode and Synthetic have no such endpoint,
  so their counts stay in the table the owner already edits through `PI_RUNS_POOL_LIMITS`,
  and the table says which rows are a published read and which are the owner's words.
  Stores:
  the same table,
  with a new distinction between the two kinds of row.
  Gives up:
  two kinds of row in one table,
  and the owner still maintains four numbers.
- **B.
  Learn the count only from a refusal,
  for every provider.**
  How:
  no count is set;
  the first 429 of a session sets it,
  and the run it ended is recorded.
  Stores:
  the learned count per pool,
  for the session.
  Gives up:
  the first refusal of a session ends a run,
  and every run started after a quiet period pays one again;
  a provider that refuses at a different count each time never settles.
- **C.
  Leave the table as it is.**
  How:
  nothing changes.
  Stores:
  the six numbers.
  Gives up:
  the rule this page exists to serve,
  and the fact that Neuralwatt publishes a live number
  the plugin already reads after a refusal but does not use to admit.

Ranking:
A > B > C.
A beats B because a refusal costs a whole run while a published endpoint costs one request,
and because Neuralwatt's guide asks callers not to hard-code its burst number.
B beats C because a learned count is at least about this account,
where C's four numbers are about nobody's account in particular.

### Question 4: what the router compares a window with

The window is the owner's.
What to compare with it is the choice.

- **A.
  Compare the request's input plus the request's own output cap,
  where the provider says the window holds both
  (recommended).**
  How:
  the router already has Pi's output cap in `options.maxTokens`
  (`clampMaxTokensToContext` computed it,
  and the router forwards it through `memberOptions`),
  and Pi never sends more than the member's own `maxTokens`;
  so both numbers are the owner's.
  A member is asked only if `estimate(input) + outputCap <= window`
  where the provider documents the window as holding the answer,
  and on `estimate(input) <= window` otherwise.
  Stores:
  one fact per provider,
  about meaning,
  not a number.
  Gives up:
  a request that would have fitted because the answer came out short is passed over,
  which is a capacity loss for members that over-deliver short answers.
- **B.
  Compare input alone everywhere,
  and let the refusal carry it.**
  How:
  as today.
  Stores:
  nothing.
  Gives up:
  the record's failure stays reachable on every member whose window holds the answer,
  which is at least one of the four.
- **C.
  Compare input plus output everywhere.**
  How:
  one rule,
  no per-provider fact.
  Stores:
  nothing.
  Gives up:
  on Alibaba's member the two capacities are published separately,
  so this passes over a qwen member that would have held the input,
  and the qwen member is the head member,
  where capacity matters most.

Ranking:
A > B > C.
A beats B because it closes the gap the record measured without typing a margin:
both numbers in the comparison are the owner's.
B beats C because B loses nothing but keeps a known failure that has already ended three runs,
while C loses capacity on the member every request starts at,
on the strength of a rule its own owner did not state.

### Question 5: where the two members this repository does not register keep their windows

`opencode-go`'s row is Pi's bundled catalog;
Synthetic's is a third-party package's table and its live read.

- **A.
  Take Pi's catalog as the read,
  and record that it is somebody else's (recommended).**
  How:
  nothing changes in code;
  the fact that the two windows arrive through Pi's registry is written where the pool's members are named,
  so nobody looks for a line in this repository and finds none.
  Stores:
  a note,
  not a number.
  Gives up:
  the age of Pi's bundled copy is Pi's release cadence,
  not ours.
- **B.
  Read each provider's own listing for these two members from our own code.**
  How:
  a small listing read per provider at mount,
  merged into the catalog the way the pair of our plugins already does.
  Stores:
  a transport per provider,
  and a fallback for the no-network case,
  which is a recording again.
  Gives up:
  two more endpoints and two more fallbacks,
  and a second place where a provider's window can disagree with Pi's copy.
- **C.
  Ask the maintainers of the two packages to read their providers.**
  How:
  no code here;
  the work lands where the catalog is made.
  Stores:
  nothing here.
  Gives up:
  this repository's member bound then depends on somebody else's decision,
  with no date.

Ranking:
A > C > B.
A beats C because it changes nothing while it makes the origin legible,
and C asks for work outside the repository before anything has been shown to be wrong.
C beats B because the package that already fetches Synthetic's listing is the right owner of that read,
and adding our own duplicate is the kind of second implementation that drifts.

### Where a number can be read when the code is built

For each of these the decision allows a build-time read,
which is cheaper than a run-time one because a failure lands on a person who is already looking:

- The Neuralwatt recording:
  `mise run //package/agent-harness-shared/neuralwatt-listing:refresh-snapshot` fetches and rewrites the chunks,
  and its last line asks for the date in `src/snapshot.ts` to be updated by hand.
  The read is at build time;
  only the date is at hand.
- The Qwen facts table:
  `refresh-snapshot` in its package regenerates the membership snapshot
  and prints the drift against the facts table,
  but it does not rewrite the facts,
  so the windows stay typed until someone edits them.
  This is the one place where a build-time read would have to grow a step:
  read `model_info` where the endpoint offers it,
  and rewrite the facts rows from it,
  refusing to guess where it is absent.

## What this page did not determine

- **Whether anything reads a provider's catalog before the first session starts.**
  I read `--list-models` and the registry's composition,
  and both show a path where a catalog is read with no session.
  I did not run Pi with `--list-models` and the pool installed,
  to see whether `PROVISIONAL_LIMITS` reaches the printed column.
  A run that does would settle Question 2's cost in one command.
- **Whether the Qwen Token Plan listing endpoint returns `model_info`.**
  Its documentation is written for Model Studio's `ListModels`;
  this package's endpoint is another host,
  and reading it needs a credential this round did not use.
  I sent no request to a provider that could refuse one,
  so nothing here rests on a refusal I caused.
- **The plan tier this account holds.**
  The pool's 5 for the qwen model is inside the top tier's published range;
  whether that range applies is not shown anywhere I read.
  The account's Pi configuration and the repository hold no tier.
- **Whether Synthetic's window holds the answer.**
  Its refusal is consistent with it and with other explanations,
  and its documentation states no relation between `context_length` and `max_output_length`.
  The record's reading stays an inference,
  and this page keeps it one.
- **What the third-party Synthetic package does when its read succeeds but the model is absent.**
  I read its fallback path and its live path.
  A model missing from a successful read is simply not registered,
  which the code shows,
  but I did not run it.
- **The exact effect of Pi's 15% margin on this member.**
  `clampMaxTokensToContext` computes a margin from the input,
  and the returned cap is then the smaller of that and the member's `maxTokens`
  (`src/member-attempt-options.ts` lines 62 to 67).
  Which number the refused requests carried in their `max_tokens` is not in the session files I read,
  so I did not compute what the member saw.

## The counts, measured

- The inventory:
  `node keep/inventory-of-typed-limits.mjs`,
  run from the worktree root,
  output in `keep/inventory-of-typed-limits.txt`.
  Totals:
  108 in 14 shipping files (106 nonzero),
  128 in 36 test files,
  63 in 10 fixture files,
  6 in 2 stand-in files,
  4 in 2 verification files;
  309 occurrences in 64 files,
  298 of them nonzero.
- The broad pass:
  `rg -n` over the same three trees for the seven limit identifiers,
  restricted to `.ts`,
  `.tsx` and `.json`,
  skipping `node_modules` and `dist`:
  626 matching lines in 104 files.
- The Neuralwatt snapshot's field counts:
  `rg -o 'max_context_length' ... | wc -l` gives 27,
  `rg -o 'max_model_len' ... | wc -l` gives 27,
  `rg -o 'max_output_tokens' ... | wc -l` gives 15.
- The four members' windows:
  read from the files named in each member's section.
- The account's Pi configuration:
  a script that printed provider names and row counts only;
  three providers,
  0 model rows,
  5 `modelOverrides`,
  each naming `contextWindow`.

## Evidence: every source read, with the date

Provider endpoints,
fetched with `curl` from the worktree on 2026-11-30.
The request and response headers are kept in the run's scratch folder under `keep/provider-docs/`:

- `GET https://api.neuralwatt.com/v1/models`,
  2026-11-29T23:17:54-05:00,
  HTTP 200,
  24 entries.
- `GET https://api.synthetic.new/openai/v1/models`,
  2026-11-29T23:18:22-05:00,
  HTTP 200,
  13 entries.
- `GET https://opencode.ai/inference/go/v1/models`,
  2026-11-29T23:18:39-05:00,
  HTTP 200,
  37 entries.

Provider documentation:

- `https://www.alibabacloud.com/help/en/model-studio/deepseek-v4-1-flash`,
  read 2026-11-29T23:19-05:00:
  context limits,
  rate limits,
  and the `-1017` snapshot section.
- `https://www.alibabacloud.com/help/en/model-studio/token-plan-faq`,
  read 2026-11-29T23:35-05:00:
  recommended concurrency by tier,
  "Rate limits are adjusted dynamically",
  the four failure classes.
- `https://docs.synthetic.new/docs/openai/models`,
  read through a search result 2026-11-29T23:19-05:00:
  the listing's shape and the `hf:moonshotai/Kimi-K3.1-Pro` example with `context_length: 524288`.
- `https://dev.synthetic.new/docs/synthetic/quotas`,
  read 2026-11-29T23:38-05:00:
  `/v2/quotas` and its `subscription` fields.
- `https://opencode.ai/docs/go/`,
  read 2026-11-29T23:19-05:00:
  the 5-hour,
  weekly and monthly allowance rules and the usage endpoint's shape.
- `https://opencode.ai/docs/console/api/models`,
  read 2026-11-29T23:36-05:00:
  `limit.context`,
  `limit.input`,
  `limit.output` and the inference lists.
- `https://docs.neuralwatt.com/guides/rate-limits.md`,
  read 2026-11-29T23:20-05:00:
  the account-level table,
  `/v1/rate_limits`' shape,
  "Do not hard-code the burst number".
- `https://docs.neuralwatt.com/api/models.md`,
  read 2026-11-29T23:21-05:00:
  `max_context_length` is "Maximum tokens (prompt + completion) the API will accept",
  `max_output_tokens` lowers a larger `max_tokens`,
  and the `scope` field.
- `https://pi.dev/docs/latest/models-configuration`,
  read 2026-11-29T23:20-05:00:
  `contextWindow` default 128000,
  `maxTokens` default 16384,
  `modelOverrides`.

Installed code,
read at the version named:

- `package/agent-harness-shared/advisor/node_modules/@earendil-works/pi-ai` 1.7.0:
  `dist/api/simple-options.js` lines 3 to 23 (`clampMaxTokensToContext` and its margin),
  `dist/utils/overflow.js` (the wordings Pi recovers from,
  per the record),
  `dist/providers/data/opencode-go.json` (`chat:deepseek-v4.1-flash`).
- `package/agent-harness-shared/advisor/node_modules/@earendil-works/pi-coding-agent` 1.7.0:
  `dist/core/provider-composer.js` lines 67,
  110 to 111,
  133 to 150,
  380 to 383,
  `dist/main.js` lines 326 and 810 to 813,
  `dist/cli/list-models.js` lines 24 to 47.
- `~/.pi/agent/npm/node_modules/@benvargas/pi-synthetic-provider` 1.2.8:
  `extensions/models.ts` lines 265 to 266,
  294 to 300,
  441 to 448.

This repository's own files are cited by path and line where each claim is made.

## What comes next

Nothing until the owner answers.
The fixes are not this page's,
and the rounds that carry them start from the answers to Questions 1 and 4,
which decide whether a refusal is remembered and what a window is compared with.
Question 2 is a code deletion either way;
Questions 3 and 5 change what a table means rather than what the code does.
