# Captures the tests replay

> Moved 2026-12-20:
> the advisor packages are now under `package/advisor`,
> and paths and names below this note are historical.
> [The move](../../../../doc/planning/claude-code-mcp-advisor.md) lists each old and new name.

Each capture below is kept on one line,
however long,
because a wrap would change the text the tests compare.

Every fixture text this package tests against is recorded here.
A captured text carries the run folder whose `summary.json` holds it under `${HOME}/temp/agent`,
the file’s modification date and its length in characters;
the tests cite this file instead of a run folder that cleanup removes.
A text with no capture carries either the installed Pi file and line that produces it,
or a statement that it is made up and the boundary it tests.

## OpenAI’s policy stop

Two runs carry the same 311 characters,
field `modelError`:

- `pi-runs/prewarm-of-a-new-worktree-acts-only-on-the-entry-it-checked-1/summary.json`,
  2026-11-18T21:46:56-05:00.
- `pi-codemode-abort-crash-troubleshooting-2026-11-18/run-1/summary.json`,
  2026-11-18T22:15:17-05:00.

The text alone is recorded,
not the wire event that carried it:
it begins with the sentence and carries no status prefix.

```text
This content was flagged for possible cybersecurity risk. If this seems wrong, try rephrasing your request. If you’re doing authorized security work that requires more cyber permissive safeguards, apply for Daybreak access via https://platform.openai.com/settings/organization/status-and-access before retrying.
```

The suite also composes a 503 whose body opens with this advisory,
`503: ` followed by the recorded advisory (`src/transient-refusal.unit.test.ts` `OPENING_IN_503`).
That composite is not a capture:
the advisory is the recorded text of this section,
and the `503: ` prefix is the installed Completions adapter's own formatting.
Boundary:
OpenAI's opening outranks a transient status,
so the request ends at the member that produced it with the rewritten stop instead of moving on.

## A provider's content block by label

Three runs ended `model-error` with one attempt on this wording,
each in field `modelError` of its `summary.json`:

- `auto-sends-a-command-to-the-recorded-machine-in-rust/summary.json` under
  `${HOME}/temp/agent/resume-codex-session-01a295da-2026-12-22/match-old-tests-with-rust-tests-run-folders/`,
  2027-01-01T17:38:40-05:00;
  the answering member read from its session file was `openrouter/meta/muse-ember-1.1`.
- `auto-exec-in-rust-is-compared-and-tried-on-real-machines/summary.json` in the same folder,
  2027-01-01T17:55:14-05:00,
  again from `openrouter/meta/muse-ember-1.1`.
- `each-provider-in-the-rust-mvm-has-a-folder-of-its-own/summary.json` in the same folder,
  2027-01-01T18:17:39-05:00,
  again from `openrouter/meta/muse-ember-1.1`,
  with the other label.

The two labels differ;
the stable part is `blocked by label`.
The full message with the first label and its request id is 95 characters;
no request id is recorded here or in any test.
The fixture keeps the block sentence alone (`src/policy-stop-fixture.ts`
`BLOCKED_BY_LABEL_STOP_TEXT`,
46 characters):

```text
Response content blocked by label 'Jailbreak'.
```

Boundary:
only a message that opens with the block sentence moves the request on;
a refusal that merely quotes it later in its text does not.
The same wording with another label (`'Violence'` in
`src/policy-stop-routing.unit.test.ts`) is a made-up boundary:
only the stable part is read,
never the label's name.
A stand-in request id in that suite proves the move log carries the
label alone and no request id.

## Synthetic’s subscription refusal, quoted form

- `pi-runs/kimi-review-since-alpha8-landing-waits-1/summary.json`,
  2026-11-10T17:43:34-05:00,
  138 characters.

The quoted form `429 "..."` is the other way a recorded refusal begins;
ten recorded values carry it and 201 begin `429: {`.

```text
429 "You've exceeded your subscription rate limits. Upgrade, or try again later. You can view your usage at https://synthetic.new/billing"
```

## NeuralWatt’s overage refusal

- `pi-runs/worktree-remove-does-not-wait-on-a-read-only-git-2/summary.json`,
  2026-11-10T21:11:23-05:00,
  795 characters.

It names `retry_strategy.suggested_initial_delay_s`,
the provider-given delay the plugin takes as the member’s hold.

```text
429: {"type":"rate_limit_error","code":"concurrent_budget_exceeded","message":"Concurrent limit reached for deepseek-ai/DeepSeek-V4.1-Flash: 6/6 slots in use. Wait for a request to complete and retry. Your subscription is in overage with auto-renew off, so pay-as-you-go limits apply until it renews. Turn auto-renew back on to restore your account level's limits: https://docs.neuralwatt.com/billing/account-levels#overage-with-auto-renew-off","retry_strategy":{"type":"concurrent_drain","suggested_initial_delay_s":1,"max_delay_s":30,"backoff":"exponential","backoff_base":2,"jitter":true},"retryable":true,"context":{"budget":6,"in_flight":6,"model":"deepseek-ai/DeepSeek-V4.1-Flash","limit_type":"concurrent","tpm_window_tokens":0,"tpm_limit":5242880,"floor":5,"burst":6,"burst_shed":false}}
```

## Stand-ins for the allowance-order quota responses

`src/allowance-quota-fixture.ts` and `src/synthetic-quota-fixture.ts` hold hand-written stand-ins,
not captures of this account's live quota bodies:

- NeuralWatt `daily_free_energy` (`kwh_included` 0.15,
  `kwh_used` 0.0421,
  `kwh_remaining` 0.1079,
  `reset_at`,
  `model_labels: ["DeepSeek-V4.1-Flash"]`) is the documented example response of
  `GET /v1/quota` (<https://docs.neuralwatt.com/api/quota>,
  response fields "Daily Free Energy",
  read 2026-12-19),
  plus the documented `null` block while no promo covers a model.
  Boundary:
  free energy left is a positive finite `kwh_remaining` whose normalized `model_labels` entry
  names the member's base model.
- Synthetic's weekly block carries `percentRemaining`,
  `nextRegenPercent` and `nextRegenAt`
  (`doc/troubleshooting/synthetic-quota-weekly-block-renamed.md`,
  "Root cause");
  the near-full case uses the owner's measured `percentRemaining` 99.98 and `nextRegenPercent` 2 of 2026-12-19.
  Boundary:
  the next tick would be lost while `percentRemaining + nextRegenPercent > 100`.
- OpenCode Go's `usage.rolling`,
  `usage.weekly` and `usage.monthly` meters with `status`,
  `percent` and `resetsAt` follow the documented example response
  (<https://opencode.ai/docs/console/go>,
  "Check how much of your usage limits you've used",
  read 2026-12-19).
  Boundary:
  the unused monthly allowance is lost at `monthly.resetsAt` while `percent < 100`.
- Ember's test catalog records are not typed in a fixture:
  `src/ember-model-fixture.ts` reads
  `vercel-ai-gateway/meta/muse-ember-1.1` and `openrouter/meta/muse-ember-1.1`
  from `@earendil-works/pi-ai`'s installed catalog
  (`vercel-ai-gateway.json` and `openrouter.json` in `dist/providers/data/`,
  read at test run time).

## Synthetic's size refusal, quoted form

Four runs ended on this text on 2026-11-29,
each with the field `modelError` in `summary.json` and the same string on the assistant record in the
Pi session file the summary names.
28 characters:

- `pi-runs/git-policy-cli-a-failure-in-the-forced-acts-detached-child-is-printed-by-the-next-command-that-reads-the-slot-1/summary.json`,
  2026-11-30T00:06:48Z.
- `pi-runs/mpm-shadow-alpha-28-read-a-lock-behind-a-dangling-link-keeps-its-installs-and-the-printed-remedy-works-where-it-is-printed-1/summary.json`,
  2026-11-30T00:13:24Z.
- `pi-runs/zfs-forced-act-the-removals-order-asks-the-act-so-two-forces-end-the-holders-they-name-1/summary.json`,
  2026-11-30T00:22:46Z.
- `pi-runs/monochromatic-lint-a-run-that-left-the-closure-rule-out-for-a-missing-dylint-driver-ends-with-a-status-of-its-own-1/summary.json`,
  2026-11-30T00:47:46Z.

```text
400 "Context limit exceeded"
```

The quoted shape comes from the body's `error` field being a JSON string rather than an object:
the `openai` SDK's `APIError.makeMessage` prints `${status} ${JSON.stringify(error)}`,
which puts the quotes there (`openai` `core/error.mjs`,
`makeMessage`),
and Pi's `normalizeProviderError` finds no plain object to unwrap,
so it keeps the SDK's message (`@earendil-works/pi-ai` dist/utils/error-body.js).
It is not Pi's `formatProviderError` shape.

The body that produces this text was not recorded,
so this round measured it against the installed `@earendil-works/pi-ai` 1.7.0 Completions adapter,
on 2026-12-01,
by driving that adapter over a loopback origin and reading the terminal text back.
`src/size-refusal.unit.test.ts` replays the shape that reproduced it,
under the region "The answer as the recorded member gave it":

- `{"error":"Context limit exceeded"}`,
  an object whose `error` is a string,
  composes this text exactly.
- `"Context limit exceeded"`,
  a bare JSON string,
  composes `400 status code (no body)`.
- `Context limit exceeded`,
  unquoted,
  composes `400 Context limit exceeded`.
- `{"error":{"message":"Context limit exceeded"}}` composes,
  as the whole text,
  `400: {"message":"Context limit exceeded"}`.

So the reading is a JSON object whose `error` value is a string,
not a body that is itself a JSON string.

Pi 1.7.0's overflow list reads none of its words
(`@earendil-works/pi-ai` dist/utils/overflow.js),
so the pool reads this text itself (`SIZE_REFUSAL_WORDINGS` in `src/rate-limit-evidence.ts`) beside Pi's own detector,
and the text is replayed by `src/size-refusal-fixture.ts` as `SIZE_REFUSAL`.

## A member's server error, quoted form

Three rounds ended on 2026-11-30 on one member's 500,
each with the field `modelError` in `summary.json`,
and the same 61 characters on every assistant record that failed:

- `pi-runs/git-policy-cli-alpha-58-read-another-file-system-is-decided-by-the-mount-and-not-by-a-device-number-alone-1/summary.json`,
  its `summary.json` last written 2026-11-30T06:24:27-05:00,
  101 failed assistant entries.
- `pi-runs/git-policy-cli-alpha-58-read-the-forced-acts-detached-child-keeps-the-slots-claim-and-its-receipt-reaches-the-next-command-1/summary.json`,
  its `summary.json` last written 2026-11-30T06:39:26-05:00,
  144 failed assistant entries.
- `pi-runs/cargo-shadow-two-tests-that-fail-when-the-suite-runs-inside-a-round-pass-or-are-shown-to-catch-a-real-defect-1/summary.json`,
  its `summary.json` last written 2026-11-30T06:36:54-05:00,
  159 failed assistant entries.

```text
500 "Error from inference backend: 500 Internal server error"
```

Every one of the 404 entries came from `synthetic/hf:deepseek-ai/DeepSeek-V4.1-Flash-1017`,
and no other error text appears in those sessions.
The quoted shape is the `openai` SDK's `APIError.makeMessage` printing a JSON-string body
(`openai` `core/error.mjs`,
`makeMessage`),
the same shape the recorded size refusal carries;
the sentence inside the body is the provider's own,
naming its inference backend and repeating the status.
Synthetic's documentation publishes no table of error statuses,
so what the wording means beyond the 500 it states is not documented.
The page read on 2026-11-30 is [its API overview](https://dev.synthetic.new/docs/api/overview).

The suite replays it from `src/server-error-fixture.ts` as `SERVER_ERROR_500_QUOTED`,
and the command-line verifier from its own copy,
which is the same 61 characters.

## A member's completion failure, quoted form

Five rounds ended on this text on 2026-11-30,
each with the field `modelError` in `summary.json`
and the same 46 characters on the assistant record that failed:

- `pi-runs/agent-harness-shared-advisor-keeps-no-typed-framing-margin-and-a-refusal-for-size-shortens-the-evidence-and-asks-again-1/summary.json`,
  2026-11-30T12:11:22-05:00,
  316 turns;
the failing record holds thinking alone.
- `pi-runs/search-shadow-link-keeps-the-bytes-of-its-directory-argument-1/summary.json`,
  2026-11-30T13:34:10-05:00,
  67 turns;
thinking alone.
- `pi-runs/mpm-shadow-cli-the-readme-says-what-0-2-7-alpha-30-does-with-a-shadow-a-shadow-started-and-with-prune-toolchain-1/summary.json`,
  2026-11-30T19:02:50-05:00,
  240 turns;
a tool call with its arguments.
- `pi-runs/git-policy-cli-the-packages-typescript-unit-tests-and-oxlint-are-clean-on-main-again-1/summary.json`,
  2026-11-30T19:05:48-05:00,
  270 turns;
a tool call beginning.
- `pi-runs/pi-shared-subagent-driver-the-rebuild-unit-task-finds-the-main-checkout-whatever-folder-it-is-started-in-1/summary.json`,
  2026-11-30T20:00:47-05:00,
  139 turns;
thinking alone.

```text
"Completion request failed. Please try again."
```

Every one came from `synthetic/hf:deepseek-ai/DeepSeek-V4.1-Flash-1017`,
and no other error text appears in those sessions.
The two quotation marks are the `openai` SDK's:
a `data.error` whose value is a bare JSON string is thrown as `APIError` with no status
(`openai` 7.59.0 `core/streaming.mjs:123`),
and `APIError.makeMessage` prints `${status} ${JSON.stringify(error)}`,
so a string body keeps its quotes while an object body's `message` prints bare
(`openai` 7.59.0 `core/error.mjs:16`).
Pi's `normalizeProviderError` finds no plain object to unwrap and keeps the SDK's message
(`@earendil-works/pi-ai` dist/utils/error-body.js),
so the pool reads a sentence with no status in it.
None of `RETRYABLE_PROVIDER_ERROR_PATTERN`'s phrases is in that sentence
(`@earendil-works/pi-ai` dist/utils/retry.js),
which is why Pi ended those five rounds instead of repeating them.

Driven through the installed Completions adapter over an in-memory body,
both a named SSE frame `event: error` carrying that string and a plain `data:` frame whose `error`
member is that string report the text byte for byte,
while an `error` object with a `message` reports the same sentence without the marks.
The suite therefore builds its body from the recorded text with the marks removed,
in `src/completion-failure-fixture.ts` as `COMPLETION_FAILURE_TEXT`.
What the sentence means beyond "this request failed" is not documented by the provider,
and the adapter reports no status for it.

The suite's four arms of exposed output are its own construction,
not captures:
the two rounds recorded a tool call and thinking,
and no round on this machine recorded a member failing after prose or before any output at all.
So `SHOWN_TEXT_DELTA`,
`THINKING_DELTA` and the two tool-call frames in
`src/completion-failure-fixture.ts` say in that file that they are stand-ins,
and each bounds one branch of the rule:
what the member had already written decides whether the request moves on,
or whether the turn is left to Pi's own retry.

## A member's own backend failure, quoted form

Two writer runs ended on this text on 2026-12-03,
each with the field `modelError` in `summary.json`
and the same 85 characters on the one assistant record that failed:

- `pi-runs/ssg-aquati-cat-design-corrections-folded-into-its-text-2026-12-03/summary.json`,
  its `summary.json` last written 2026-12-03T04:36:59-05:00,
  39 turns;
  `endReason` `model-error`,
  `retries` 0,
  `rateLimitErrors` 0,
  `modelErrorAttempts` 1;
  the failing record holds 38 output tokens,
  88 characters of thinking
  and one tool call.
- `pi-runs/ssg-aquati-cat-updated-date-counts-content-with-a-skip-list-2026-12-03/summary.json`,
  its `summary.json` last written 2026-12-03T05:06:43-05:00,
  128 turns;
  the same three counts;
  the failing record holds 328 output tokens
  and 1,358 characters of thinking.

```text
"Error from inference backend: engine-core error: engine core reported fatal failure"
```

Both came from `synthetic/hf:deepseek-ai/DeepSeek-V4.1-Flash-1017` over `openai-completions`,
as the sessions named in their summaries hold on their last assistant record,
and neither session holds any other error text.
The shape is the completion failure's:
two quotation marks the SDK printed around a body whose `error` was a bare JSON string,
and no status in front of it,
because a mid-stream `error` frame carries none
(`openai` 7.59.0 `core/streaming.mjs`,
`core/error.mjs` `makeMessage`).
The sentence inside the marks is the provider's own,
and its prefix is the one the recorded 500 carries behind a status
("A member's server error,
quoted form").
Neither run's record says what the backend's fatal failure was,
and Synthetic's documentation read on 2026-11-30 publishes no table of backend errors
([its API overview](https://dev.synthetic.new/docs/api/overview)).

The suite replays it from `src/backend-failure-fixture.ts` as `BACKEND_FAILURE_TEXT`,
through the installed Completions adapter over an in-memory body,
and that body reports the recorded 85 characters byte for byte;
a body whose `error` is an object reports the same sentence without the marks.
The suite's four arms of exposed output are the completion failure's own construction,
not captures:
the two rounds recorded thinking and a tool call,
and the frames that carried either were not kept.

## A member's answer that it did not begin responding in time, quoted form

Two runs ended on this text on 2026-12-04,
each with the field `modelError` in `summary.json`
and the same 57 characters on the assistant record that failed:

- `pi-runs/pi-plugin-the-verification-hosts-of-eight-packages-carry-what-pi-1.8.0-asks-of-an-extension-api-1/summary.json`,
  its `summary.json` last written 2026-12-04T05:37:14-05:00,
  57 turns;
  `endReason` `model-error`,
  `retries` 0,
  `rateLimitErrors` 0,
  `modelErrorAttempts` 1;
  the failing record holds no text,
  no thinking and no tool call.
- `pi-runs/mpm-shadow-cli-the-pass-that-removes-old-tool-versions-keeps-and-removes-what-the-owners-cleanup-decisions-name-2/summary.json`,
  its `summary.json` last written 2026-12-04T05:37:13-05:00,
  17 turns;
  the same three counts;
  the failing record holds no text,
  no thinking and no tool call.

```text
The model did not begin responding in time. Please retry.
```

Neither run's `summary.json` holds any other error text,
and neither session records a retry or a rate-limit error around it.
The answer carries no status in front of it and no quotation marks around it,
which is the shape the `openai` SDK prints for a body whose `error` is an object with a `message`
(`openai` 7.59.0 `core/error.mjs`,
`makeMessage`),
not the shape of a bare JSON string body that the two captures above keep.
The failing record's `stop` is `error`,
so the answer arrives as a terminal assistant message and not as text of its own.

No program on this machine writes that sentence.
A search of the whole pnpm store,
48 GB,
for `did not begin responding` found no file at all,
while the same search found 7,874 files holding Pi's own `stream was interrupted`
and 4 holding `Server did not respond in time`.
So it is a member's answer,
and which member answered it is not established:
neither `summary.json` nor the feed's failing record names a provider or a model,
and the session file's own record was not read.

Neither run's summary records how long the member took to answer it,
so the time the sentence names is the member's own and no setting here decides it.
The pool sets no deadline on a member before its first token,
and `src/member-attempt-options.ts` forwards the caller's `timeoutMs` untouched.

The suite replays it from `src/no-response-in-time-fixture.ts` as `NO_RESPONSE_IN_TIME_TEXT`,
through the installed Completions adapter over an in-memory body
whose `error` is an object naming that message,
which is the shape that reports the recorded 57 characters byte for byte.
The arms of exposed output the fixture offers beyond `none`
are the completion failure's own construction rather than captures:
both rounds recorded nothing before the sentence,
and a provider can raise it on a stream that has already carried something.

## Synthetic's spent-balance answer, quoted form

Two runs ended on this text on 2026-12-01,
each with the field `modelError` in `summary.json`
and the same 113 characters on the single failed assistant record of its Pi session file,
whose `provider` and `model` fields name `synthetic/hf:deepseek-ai/DeepSeek-V4.1-Flash-1017`:

- `pi-runs/mpm-shadow-cli-two-more-source-files-come-under-the-linters-line-bound-each-split-by-what-its-parts-do-1/summary.json`,
  its `summary.json` last written 2026-12-01T05:14:58-05:00,
  238 turns;
  `retries` 0,
  `rateLimitErrors` 0,
  `modelErrorAttempts` 1.
- `pi-runs/git-policy-cli-a-rented-machines-preparation-builds-openssh-and-the-machine-still-answers-ssh-after-it-1/summary.json`,
  its `summary.json` last written 2026-12-01T05:45:11-05:00,
  358 turns;
  the same three counts,
  and a rented machine stood while the round ran.

```text
402 "Insufficient quota and token balance: consider upgrading your subscription on https://synthetic.new/billing"
```

Both failed records have an empty `content` array and zero input and output tokens,
so the member had produced nothing when it answered,
and neither run has any other error text.
The pool's own log in each run's worktree holds no move for either answer.
Those are the `[rate-limit-fallback]` lines of `node_modules/.monochromatic/2026-12-01/`:
no member was named as handed on,
no hold was recorded,
and the answer went up as it arrived.

The quoted shape is the `openai` SDK's `APIError.makeMessage`,
printing a body whose `error` field is a JSON string,
the shape the recorded size refusal and the recorded 500 carry as well
(`openai` 7.59.0 `core/error.mjs`,
`makeMessage`,
and `APIError.generate` has no branch for 402,
so it is the plain `APIError`).
The body itself was not recorded,
so this round measured which one composes the recorded text.
On 2026-12-01 this round drove the Completions adapter of the installed `@earendil-works/pi-ai` 1.7.0,
over a stubbed transport,
and sent five candidate bodies at status 402,
reading each terminal `errorMessage` back.

- An object whose `error` is the sentence as a JSON string,
  119 characters,
  composed the recorded 113 characters byte for byte.
- An object-form `error` composed a `402:` line holding that object's `message` and `type`,
  without the sentence's quotation marks.
- A bare JSON string composed `402 status code (no body)`.
- The sentence alone and unquoted composed `402` and the sentence.
- One character added to the sentence composed 114 characters,
  a control that the equality above is a measurement and not an accident of the loop.

So the body is a JSON object whose `error` value is a string,
the same shape the recorded size refusal was measured to come from.
The suite replays it from `src/spent-quota-fixture.ts` as `SPENT_QUOTA` and `SPENT_QUOTA_BODY_ERROR`,
and the command-line verifier from its own copy,
which is the same 113 characters.

Neither run's record says why the plan's balance was spent,
and Synthetic's documentation read on 2026-11-30 publishes no such status table
([its API overview](https://dev.synthetic.new/docs/api/overview));
what the sentence says is that no request can be served until the balance is paid.

## Transport failures the installed adapters report

Captured on 2026-11-26 on this machine,
node v26.13.1 with the undici it bundles,
by driving the installed `openai-completions` and `openai-responses` adapters over real loopback sockets and over
undici-shaped failures,
then reading the terminal `errorMessage` the pool reads.
Both adapters reported every text identically.
The driving script is kept as `capture-transport-errors.ts` in the round folder of issue 6515's round
(2026-11-26).

Measured on a real socket or real resolver,
so the shape is what Pi produces rather than a guess:

- `Connection error.: connect ECONNREFUSED 127.0.0.1:<port>`,
  a closed loopback port.
  The port is bound at capture time,
  so the suites replay `127.0.0.1:443` instead.
- `Connection error.: read ECONNRESET`,
  a loopback server that accepted and closed without a byte.
- `terminated: other side closed (UND_ERR_SOCKET)`,
  a loopback server that sent a 200 stream header
  and destroyed the socket.
  The response hook saw status 200 and nothing was exposed to Pi.
- `Connection error.: getaddrinfo ENOTFOUND no-such-host.invalid`,
  the host's own resolver.

Reproduced from an undici-shaped fetch failure,
because this host cannot make the transport raise them:
a black-hole address answered `connect ENETUNREACH` here,
and `EAI_AGAIN` needs a resolver
that fails temporarily rather than denying a name.

- `Request timed out.: Connect Timeout Error (attempted address: stand-in.example:443, timeout: 10000ms) (UND_ERR_CONNECT_TIMEOUT)`,
  which is byte for byte the text the live failure of 2026-11-26 recorded,
  with the host and port replaced.
  The wrapper sentence is the `openai` SDK's `APIConnectionTimeoutError` default
  (`openai` 7.59.0 `core/error.mjs`),
  and the parenthesised code is Pi's `withCauseDetail`.
- `Connection error.: getaddrinfo EAI_AGAIN no-such-host.invalid`.

The suites replay all six from one fixture (`src/transport-failure-fixture.ts`),
and `src/adapter-transport-failure.unit.test.ts` reads every text back from both adapters,
so a change in Pi's formatting fails that suite rather than silently disabling the move.

## Texts taken from the installed Pi, with file and line

These stand for Pi's own behaviour.
The source is the installed build,
not a capture;
each line was read at `@earendil-works/pi-coding-agent` 1.5.2 and `@earendil-works/pi-ai` 1.5.2 in this worktree's
`node_modules`.

- The pool's provisional window and output limit
  (`src/model-pools.ts`):
  Pi's own fallback for a model that declares no window,
  `dist/core/provider-composer.js` `modelFromJson`.
  No file in this package states it as a literal since 2026-11-30.
  The build asks the installed release for the pair,
  and writes it into `src/pi-fallback-limits.generated.ts`,
  which Git ignores (`doc/pi-fallback-limits.md`).
  The two numbers this line used to list were read at Pi 1.5.2.
  The build that wrote the pair for this package's last check read them at 1.7.0.
- The `<provider> API error (<status>): <body>` and `<status>: <body>` refusal shapes,
  and the `unknown: <body>` form a failure with no status takes
  (`src/stand-in-pi-fixture.ts` `rateLimitRefusal`,
  `src/policy-stop-fixture.ts`,
  `src/adapter-refusal.unit.test.ts`):
  `dist/utils/error-body.js` `formatProviderError`.
- The phrase the pool's own failure states,
  `exceeds the context window`
  (`src/request-too-large.ts`):
  one of the wordings Pi's overflow detector reads,
  `@earendil-works/pi-ai` dist/utils/overflow.js,
  `/exceeds the context window/i`.
  `src/size-refusal.unit.test.ts` holds the whole message against the installed `isContextOverflow`,
  and against the same message with the phrase removed,
  so a release that stops reading it turns that control red.
- The retry and non-retry vocabulary `src/policy-stop-message.ts` strips
  (`RETRY_PHRASES`,
  `SEPARATED_PHRASES`):
  Pi's transient-error classifier,
  `@earendil-works/pi-ai` `dist/utils/retry.js`.
- The classifier examples `src/policy-stop-routing.unit.test.ts` replays under `TRANSIENT_SPANS`
  (`'503'`,
  `'networkerror'`,
  `'timed out'`,
  `'server_busy'`,
  `'ResourceExhausted'`,
  the fetch and HTTP/2 phrasings):
  the same classifier's patterns,
  `dist/utils/retry.js`.
- The default stand-in member windows and output limits,
  and every `TARGETS` model id and base URL
  (`src/stand-in-pi-fixture.ts`):
  the installed provider catalogs,
  `@earendil-works/pi-ai` `dist/providers/data/*.json`,
  and the member extension sources under `package/pi-plugin/`.
- The members both pools ask,
  in their order (`src/member-order-fixture.ts`):
  `.agents/skills/pi-as-subagent` `SKILL.md`,
  section "Who writes and who reviews",
  as that file cites its owner decisions.
- Qwen's `Requests rate limit exceeded` wording and its one-minute advice
  (`src/quota-reentry.unit.test.ts`):
  the Token Plan FAQ,
  section "Rate limiting and concurrency",
  as the constant's comment quotes it.

## Made-up texts, and the boundary each tests

No capture of these exists on this machine,
and none is a provider's documented wording.
Each is here so a reader never mistakes it for evidence.

- `Too many requests` and `Request allowance exhausted for the current window`
  (`src/stand-in-pi-fixture.ts` `rateLimitRefusal`,
  `src/adapter-refusal.unit.test.ts`):
  a 429 body.
  Boundary:
  the installed adapter's refusal formatting,
  compared byte for byte in `src/adapter-refusal.unit.test.ts`.
- `Fixture system instruction` and `Fixture request` (`src/stand-in-pi-fixture.ts` `TRANSCRIPT`):
  boundary:
  the transcript object reaching a member is the one the caller supplied.
- `503: {"error":{"message":"Service temporarily unavailable","type":"server_error"}}`
  (`src/transient-refusal.unit.test.ts`,
  `src/verify-stand-in-member-extension.ts`):
  a provider's capacity 503.
  Boundary:
  the status a refusal opens with,
  which is the only part the pool reads.
- `503: {"error":{"message":"Request blocked by safety policy","type":"server_error"}}` and
  `503: {"error":{"message":"Upstream says a possible risk applies","type":"server_error"}}`
  (`src/transient-refusal.unit.test.ts` `POLICY_WORDED_503S`):
  a capacity 503 whose body carries policy wording.
  Boundary:
  the transient status the refusal opens with decides the handoff,
  so wording inside the body cannot turn it into a stop that ends the request at that member;
  OpenAI's opening is the one exception,
  recorded as `OPENING_IN_503`.
- `523: Error 523: origin is unreachable` (`src/transient-refusal.unit.test.ts`,
  `src/verify-stand-in-member-extension.ts`) and `522: Error 522: connection timed out`
  (`src/transient-refusal.unit.test.ts`):
  the Cloudflare origin error headings.
  Boundary:
  the status a refusal opens with,
  so the pool moves the request on before Pi's own classifier reads `timed out`.
  The wording is Cloudflare's published error page for each status
  (<https://developers.cloudflare.com/support/troubleshooting/http-status-codes/cloudflare-5xx-errors/>,
  read 2026-11-19),
  and the `<status>: ` prefix is the installed adapter's formatting.
  No run folder still on this machine holds either text;
  a measured 522 run that used the heading verbatim is recorded in `doc/hybrid-native-virtual-model-prototype.md`,
  under “Where this brief's fact list is wrong”.
- `429: OpenAI API error (523): upstream unavailable` and
  `429:openai api error (523): upstream unavailable` (`src/transient-refusal.unit.test.ts`):
  boundary:
  the refusal's own leading 429 decides,
  so a body that quotes a Responses failure label
  for a Cloudflare status stays a rate limit instead of becoming transient.
  The unspaced spelling writes the same quote with no space after the 429's colon,
  which no adapter writes.
- `standin API error (523): origin is unreachable` (`src/transient-refusal.unit.test.ts`):
  a Responses failure label for a non-OpenAI provider.
  Boundary:
  the label opens the text,
  so the pool reads the status from it with no response exposed by the adapter.
- The `Retry-After` hold (`src/transient-refusal.unit.test.ts`,
  the `transientHold` case) drives a hand-made `onResponse` call on a 503.
  No installed adapter makes that call,
  because each calls the hook after a successful response alone,
  as `README.md` states under "Changing limits".
  Boundary:
  the header path the plugin keeps for an adapter that starts exposing failed responses.
- `400 The request named 402 in a field`,
  from `STATUS_MENTIONED_NOT_STATED` in `src/spent-quota-fixture.ts`,
  which `src/member-spent-quota.unit.test.ts` replays:
  a refusal that mentions the spent status inside its body.
  Boundary:
  the status is read from the answer's leading token or from the response the adapter exposed,
  so a 400 whose body happens to name 402 ends the request at that member.
- `Provider returned an error` (`src/member-spent-quota.unit.test.ts`,
  the exposed-status case):
  a failure whose text names no status.
  Boundary:
  the status the response hook exposed decides,
  and without one the text does.
- The `Retry-After` hold of `src/member-spent-quota.unit.test.ts` (`NAMED_HOLD_SECONDS`)
  drives a hand-made `onResponse` call on a 402.
  The recorded answer carries no timing,
  so the boundary is the header path a refusal with a named time takes,
  the same path `src/transient-refusal.unit.test.ts` pins for a 503.
- `401 Unauthorized: contact support with request 429`,
  `Request timed out`,
  `400 The request was malformed`,
  `4290 tokens exceeded the window`
  (`src/routing.unit.test.ts` `TERMINAL_ERRORS`):
  boundary:
  a failure is not a refusal unless it opens with a status,
  so a mention of 429,
  a timeout phrase,
  a 400 that names no size and a number that begins with 429 all end the request at that member.
  A refusal for the size of the request is not one of these any more:
  `src/size-refusal.unit.test.ts` decides that case.
- `500: {"error":{"message":"Internal server error","type":"server_error"}}`,
  `502: {"error":{"message":"Bad gateway","type":"server_error"}}` and
  `504: {"error":{"message":"Gateway timeout","type":"server_error"}}`
  (`src/server-error-fixture.ts` `SERVER_ERROR_500_COMPOSED` and `GATEWAY_ERRORS_COMPOSED`):
  a member's server error and the two gateway failures in a Completions body.
  Boundary:
  the status the refusal opens with,
  which is the only part the pool reads.
  The `<status>: ` prefix is the installed adapter's formatting
  (`@earendil-works/pi-ai` dist/utils/error-body.js,
  `formatProviderError`);
  the bodies are this fixture's own.
- `500: upstream closed the connection (ECONNRESET)`
  (`src/server-error-fixture.ts` `SERVER_ERROR_NAMING_A_TRANSPORT_CODE`):
  boundary:
  a member that answered with a status is not one that could not be reached,
  whatever its body names,
  so the request is answered further along rather than counted as a transport failure.
- `400 "Request rejected"` (`src/size-refusal-fixture.ts` `UNRECOGNIZED_REFUSAL`,
  the command-line control arm):
  a 400 in the recorded refusal's quoted shape whose text names no size.
  Boundary:
  neither Pi's overflow list nor this pool reads it,
  so the turn ends on that member's own error with nothing compacted and nothing retried.
- `400 Connection reset by an upstream proxy (ECONNRESET)` (`src/unreachable-member.unit.test.ts`
  `REFUSAL_NAMING_A_CODE`):
  boundary:
  a member that answered with an HTTP refusal is not a member
  that could not be reached,
  whatever its body names.
- `Fixture answer cut short` (`src/unreachable-member.unit.test.ts`,
  the after-output case):
  the text a member exposes before its connection dies.
  Boundary:
  a transport failure after output ends the request at that member.
- `Provider returned an error` (`src/routing.unit.test.ts`,
  `src/transient-refusal.unit.test.ts`):
  a failure whose text names no status.
  Boundary:
  the status the response hook exposes decides,
  and without one the text does.
- `429: {not json` (`src/routing.unit.test.ts`):
  a refusal whose body cannot be parsed.
  Boundary:
  an unreadable body names no delay,
  and the refusal still moves the request on.
- `'six minutes'`,
  `'6w'`,
  `'1.'`,
  `'1m30'` (`src/quota-routing.unit.test.ts`):
  malformed reset durations.
  Boundary:
  a partially parsed duration names no deadline.
- The single-slot overage bodies modelled on the recorded refusal
  (`src/quota-routing.unit.test.ts`) and the one-hour `retry_strategy` body:
  boundaries:
  an observed cap of one slot,
  and the cap on a delay a body may set.
- The Synthetic weekly,
  legacy-weekly and subscription bodies (`src/synthetic-quota-fixture.ts`):
  boundaries:
  the current and previous weekly key names,
  and a request count at its limit.
  Their key names come from `doc/troubleshooting/synthetic-quota-weekly-block-renamed.md`;
  that a depleted window holds the member only when it also names a reset time is an inference recorded in the
  fixture's own comment.
- `Bearer stand-in-header-only`,
  `Basic stand-in`,
  `Stand-in registry resolution failure`,
  `Stand-in registry refusal`,
  `stand-in transport failure`,
  `{ name: 'stand-in resolver failure' }`
  (`src/quota-auth-and-cancel.unit.test.ts`):
  boundaries:
  a header-only bearer is used and unrelated headers are not forwarded;
  a non-Bearer value,
  a resolver exception,
  a registry refusal and a non-Error transport failure all leave the member admitted and send no quota request.
- `stand-in-outer-key`,
  `stand-in-outer-header`,
  `CREDENTIAL_MARKER` (`src/routing.unit.test.ts`):
  boundary:
  nothing the caller supplied as a credential reaches a member.
- `tool-fixture` and `fixtureTool` (`src/routing.unit.test.ts`):
  boundary:
  once a tool event was exposed,
  a failure ends the request at that member instead of being retried elsewhere.
- `Request flagged as a possible risk`,
  `Rejected by the content-filter. Contact support.`,
  `Blocked by safety_policy. Contact support.`,
  `Blocked for a safety violation. Contact support.`
  and `Blocked for a policy violation. Contact support.` (`src/policy-stop-routing.unit.test.ts`
  `OTHER_POLICY_MESSAGES`):
  boundary:
  a content stop with no provider block wording and no OpenAI opening
  ends the request only when it merely quotes OpenAI's sentence;
  before output it otherwise moves the request on once,
  like the block by label.
- `Server_busy, RAtE-Limit, and please retry your request. Reference abc429xyz.` and the retained
  detail `Reference İ😀abc429xyz, 1503, and rate\nlimit.` (`src/policy-stop-routing.unit.test.ts`):
  boundaries:
  every span Pi's classifier would retry is removed from a stop's message,
  and near matches,
  Unicode text and split words are kept.
- `Stand-in <member> answered a <N>-character request.` (`src/verify-stand-in-member-extension.ts`):
  boundary:
  a stand-in answer names the member that produced it and the request size it saw.
- The repeated `x` padding of `src/member-limits-fixture.ts`
  (`paddingOf`,
  `paddingAboveWindow`,
  `paddingBelowWindow`,
  `paddingNearWindow`) and `src/request-size.unit.test.ts` (`PADDING`):
  boundary:
  a request's estimated size,
  which decides whether a member's own window can hold it
  and whether the same member is asked again on the next request.
  No provider writes this text,
  and no claim about a provider's wording rests on it.
