# @monochromatic-dev/pi-shared-model-review

Shared structured model-review transport and availability fallback orchestration for Pi plugins.

The package is infrastructure rather than an extension.
It registers no commands,
tools,
renderers,
or lifecycle hooks.
Callers own model selection,
auth resolution,
prompts,
verdict schemas,
and interpretation of valid verdicts.

## Pi dependency trust

PZF:
Minimize Pi dependencies,
including in Pi and DSH integrations.
Pi's dependency hygiene and code quality have not been cleared for high trust.

## Structured attempt

The package exports the pieces of one reviewer attempt rather than a complete
attempt runner:

- `runStructuredToolRequest()` runs the initial forced-tool request and returns
  the tool arguments or the text the reviewer wrote when it omitted the tool
- `runStructuredJsonRetries()` runs one direct-JSON request and retries once
  when the first direct-JSON response is empty
- `structuredReviewSignal()` composes a caller cancellation signal with one
  attempt deadline
- `extractStructuredJson()` extracts a balanced JSON object from explanatory
  text

The caller supplies a `StructuredReviewToolRequest`,
a `StructuredReviewJsonRequest`,
its own strict parser,
and the direct-JSON retry prompt builder.
Unexpected tools,
malformed JSON,
contract failures,
timeouts,
and auth or provider failures reject the attempt.

A provider that refuses,
throttles,
or aborts a request ends its stream with an `error` event.
Collection turns that event into `StructuredReviewProviderError`,
carrying the provider's `errorMessage` and reported stop reason,
so the caller records one failed candidate and falls back,
instead of retrying a request for text the provider never sent.
A genuinely omitted tool call still reports no tool call with the text the reviewer wrote.

Complete attempt orchestration lives in the consumer:
`runGoalReviewerAttempt()` in `package/pi-plugin/goal/src/review-attempts.ts`
runs one using these exports.

## Availability fallback

Fallback orchestration is owned by the consumer,
not this package.
`package/pi-plugin/goal/src/review-runner.ts` runs the initially selected
candidate first,
activates fallback only after an attempt failure,
runs up to two distinct fallback candidates concurrently,
and returns the first valid verdict through `runGoalReviewerPool()`.
A valid denial is a successful verdict and can win the race.
Fallback is availability recovery,
not consensus voting.

`ReviewUnavailableError` reports every attempted candidate
and normalized failure diagnostic
when no candidate returns a valid verdict.

## A provider's refusal for the size of a request

`readProviderSizeRefusal()` reads one terminal provider failure.
It says whether that failure is a refusal for the size of the request,
and which counts the refusal named.
Recognition delegates to pi's own `isContextOverflow`
(`@earendil-works/pi-ai` `dist/utils/overflow.js`),
so this package and pi's own compaction agree on every wording pi learns.
It adds the one wording four runs on this machine met that list misses,
`400 "Context limit exceeded"`
(`package/pi-plugin/rate-limit-fallback/doc/captures.md`,
"Synthetic's size refusal,
quoted form").
That wording is the same one the rate-limit-fallback plugin's `SIZE_REFUSAL_WORDINGS` holds.
No package of this workspace may depend on a Pi plugin,
because loading one registers its provider beside the caller's own transport.
So the wording is duplicated by name at its entry rather than copied silently.

The counts are read whatever the recognition decides,
because which count is a ceiling is the caller's rule.
Only the caller knows how large the request it sent was.
What a caller does with them is the caller's policy.
The goal plugin's policy is to shorten the evidence,
and to ask again.

## Provider dispatch

`dispatchProviderStream()` sends one isolated request through the lazy Pi AI
provider module that the dispatch table records for the selected model's `api`,
and `PROVIDER_STREAMS_BY_API` is that table.
Each key names the API its module implements,
so the table is the only per-provider statement in the package.
An unregistered API fails with a message listing every registered one.

Tests drive the table with fake provider modules,
which keeps the Bedrock and Google entries covered without adding their optional SDKs as dependencies.

## Consumer boundary

The repository-owned goal extension uses this package for independent completion review.
Auto-mode's legacy judge extension used it before that extension was removed;
its record is `package-paused/pi-plugin/auto-mode/doc/historical-extension-and-migration.md`.
The size-refusal reading is here,
because this package already owns the provider failure a caller meets.
A plugin cannot be a dependency of another plugin.
